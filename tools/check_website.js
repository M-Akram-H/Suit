// Watches a website Suit exported, in a real browser, the way a visitor would: it plays,
// Next and Rewind work, the notes and the PDF are there, and nothing goes wrong in the
// page. For a website locked with a password, also that the page asks for it, refuses a
// wrong one, opens with the right one, remembers it on a reload and not in another
// browser, and explains itself when opened from the disk.
//
// usage: node tools/check_website.js FOLDER [PASSWORD] [SCREENSHOTS]
//
// Needs Playwright with its Chromium (`npm install playwright && npx playwright install
// chromium`). The folder is served by this script, on a port of its own at 127.0.0.1.
// Exits non-zero if anything is not as it should be.

"use strict";

const fs = require("fs");
const http = require("http");
const path = require("path");
const { chromium } = require("playwright");

const [folder, password, shots] = process.argv.slice(2);
if (!folder) {
  console.error("usage: node tools/check_website.js FOLDER [PASSWORD] [SCREENSHOTS]");
  process.exit(2);
}
const root = path.resolve(folder);
const kinds = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".png": "image/png",
  ".mp4": "video/mp4",
  ".pdf": "application/pdf",
};

/** The folder, as a host serves it. Videos support ranges, which browsers ask for. */
function serve() {
  const server = http.createServer((request, answer) => {
    const asked = decodeURIComponent(new URL(request.url, "http://here").pathname);
    let file = path.join(root, asked);
    if (!file.startsWith(root)) return answer.writeHead(404).end();
    if (fs.existsSync(file) && fs.statSync(file).isDirectory())
      file = path.join(file, "index.html");
    if (!fs.existsSync(file)) return answer.writeHead(404).end();
    const size = fs.statSync(file).size;
    const type = kinds[path.extname(file)] || "application/octet-stream";
    const range = /bytes=(\d*)-(\d*)/.exec(request.headers.range || "");
    if (range) {
      const start = range[1] ? Number(range[1]) : 0;
      const end = range[2] ? Number(range[2]) : size - 1;
      answer.writeHead(206, {
        "Content-Type": type,
        "Content-Range": `bytes ${start}-${end}/${size}`,
        "Content-Length": end - start + 1,
      });
      return fs.createReadStream(file, { start, end }).pipe(answer);
    }
    answer.writeHead(200, { "Content-Type": type, "Content-Length": size });
    fs.createReadStream(file).pipe(answer);
  });
  return new Promise((resolve) => server.listen(0, "127.0.0.1", () => resolve(server)));
}

let failed = false;
function check(what, ok) {
  console.log(`${ok ? "ok  " : "FAIL"} ${what}`);
  if (!ok) failed = true;
}

/** Waits until the slide showing is `key` (`3f`: the fourth, forwards) and plays. */
function playing(page, key) {
  return page.waitForFunction(
    (key) => {
      const shown = document.querySelector("#screen .shown");
      if (!shown || (key && shown.dataset.key !== key)) return false;
      return shown.tagName === "IMG" || shown.currentTime > 0.05 || shown.ended;
    },
    key,
    { timeout: 15000 },
  );
}

(async () => {
  const deckJs = fs.readFileSync(path.join(root, "deck.js"), "utf8");
  const locked = deckJs.includes('"locked"');
  if (locked && !password) {
    console.error("This website is locked: give its password after the folder.");
    process.exit(2);
  }
  if (shots) fs.mkdirSync(shots, { recursive: true });
  const shot = (page, name) => shots && page.screenshot({ path: path.join(shots, name) });
  const server = await serve();
  const address = `http://127.0.0.1:${server.address().port}/`;
  const browser = await chromium.launch();
  const context = await browser.newContext({
    acceptDownloads: true,
    viewport: { width: 960, height: 600 },
  });
  const page = await context.newPage();
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("console", (message) => message.type() === "error" && errors.push(message.text()));

  await page.goto(address + "#2");
  if (locked) {
    await page.waitForSelector("#lock:not([hidden])");
    check(
      "the page is called Protected presentation",
      (await page.title()) === "Protected presentation",
    );
    check("no controls before the password", !(await page.isVisible("#controls")));
    await shot(page, "1-locked.png");
    await page.fill("#password", `${password} not`);
    await page.press("#password", "Enter");
    await page.waitForSelector("#lock .said.wrong:not([hidden])", { timeout: 15000 });
    check(
      "a wrong password is refused",
      (await page.textContent("#lock .said")) === "That is not the password.",
    );
    await page.fill("#password", password);
    await page.press("#password", "Enter");
    await page.waitForSelector("#lock", { state: "hidden", timeout: 15000 });
    check("the right password opens it", true);
    check("the page has the deck's name now", (await page.title()) !== "Protected presentation");
  }
  await playing(page, "1f");
  check(
    "it begins at the slide in the address (#2)",
    (await page.textContent("#place span")).startsWith("2 /"),
  );
  const source = await page.getAttribute("#screen .shown", "src");
  check(
    `the slide plays from ${locked ? "a decrypted copy" : "its file"}`,
    source.startsWith(locked ? "blob:" : "videos/"),
  );
  await page.mouse.move(400, 300);
  await shot(page, "2-playing.png");

  const count = Number((await page.textContent("#place span")).split("/")[1]);
  if (count > 2) {
    await page.keyboard.press("ArrowRight");
    await playing(page, "2f");
    check("Next plays the next slide", true);
    await page.keyboard.press("v");
    await playing(page, "1b");
    check("V plays the slide before backwards", true);
  }
  const notes = await page.evaluate(() => document.body.classList.contains("has-notes"));
  if (notes) {
    await page.keyboard.press("n");
    check("N shows the notes", await page.isVisible("#notes"));
    await page.keyboard.press("n");
  }
  for (let i = 0; i < count; i++) {
    await page.keyboard.press("ArrowRight");
    await page.waitForTimeout(200);
  }
  await page.keyboard.press("Home");
  await playing(page, "0f");
  const kept = await page.evaluate(() => document.querySelectorAll("#screen > *").length);
  check(`the slides far away are let go of (${kept} kept)`, kept <= 6);

  await page.mouse.move(400, 300);
  if (await page.isVisible("#pdf")) {
    const [download] = await Promise.all([page.waitForEvent("download"), page.click("#pdf")]);
    const saved = await download.path();
    const head = fs.readFileSync(saved).subarray(0, 5).toString();
    check(`the PDF downloads (${download.suggestedFilename()})`, head === "%PDF-");
  }

  if (locked) {
    await page.reload();
    await playing(page, null);
    check("a reload does not ask again", !(await page.isVisible("#lock")));
    const other = await (await browser.newContext()).newPage();
    await other.goto(address);
    await other.waitForSelector("#lock:not([hidden])");
    check("another visitor is asked", true);
    const disk = await (await browser.newContext()).newPage();
    await disk.goto("file://" + path.join(root, "index.html"));
    await disk.waitForSelector("#problem:not([hidden])");
    check("opened from the disk, it says how to watch it", !(await disk.isVisible("#lock")));
    await shot(disk, "3-from-the-disk.png");
  }

  check(
    `nothing went wrong in the page${errors.length ? ": " + errors.join(" | ") : ""}`,
    errors.length === 0,
  );
  await browser.close();
  server.close();
  process.exit(failed ? 1 : 0);
})().catch((error) => {
  console.error(error);
  process.exit(1);
});
