//! Making a website of a deck, against real Manim, so ignored unless asked for:
//! `cargo test -p suit-export -- --ignored`

use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, PoisonError},
    thread,
    time::Duration,
};

use suit_check::check;
use suit_core::Deck;
use suit_export::{
    lock::{self, Lock},
    pdf::Pages,
    site::{Job, Request},
};
use suit_render::Sidecar;
use suit_sig::Signature;

/// Manim runs one at a time per cache directory, so these tests must not overlap.
fn alone() -> MutexGuard<'static, ()> {
    static TURN: Mutex<()> = Mutex::new(());
    TURN.lock().unwrap_or_else(PoisonError::into_inner)
}

fn sample() -> Deck {
    let text = include_str!("../../../examples/sample.suit.json");
    serde_json::from_str(text).expect("the sample deck is a deck")
}

/// A folder of its own for each test, empty.
fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("suit-website-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    folder
}

fn request(folder: &Path, height: u32) -> Request {
    let deck = sample();
    let sig = Signature::builtin();
    let checked = check(&deck, &sig);
    Request {
        deck,
        checked,
        sig,
        title: "Sample <talk>".to_owned(),
        folder: folder.to_path_buf(),
        height: Some(height),
        notes: true,
        pdf: Some(Pages::Slides),
        processor_only: false,
        snapshots: None,
        sidecar: Sidecar::locate(Path::new(env!("CARGO_MANIFEST_DIR"))),
        password: None,
    }
}

/// How many pictures every video of a website has, and the colour in the middle of its
/// first and of its last one: asked of the Python that made them.
fn videos(folder: &Path) -> Vec<(String, usize, [i64; 3], [i64; 3])> {
    const LOOK: &str = r#"
import sys, pathlib, av
for file in sorted(pathlib.Path(sys.argv[1]).glob("*.mp4")):
    with av.open(str(file)) as video:
        seen = [frame for frame in video.decode(video=0)]
    def middle(frame):
        picture = frame.to_ndarray(format="rgb24")
        return " ".join(str(int(part)) for part in picture[picture.shape[0] // 2, picture.shape[1] // 2])
    print(file.name, len(seen), middle(seen[0]), middle(seen[-1]))
"#;
    let python = Sidecar::locate(Path::new(env!("CARGO_MANIFEST_DIR")));
    let said = std::process::Command::new(python.python())
        .args(["-c", LOOK])
        .arg(folder.join("videos"))
        .output()
        .expect("Python runs");
    assert!(
        said.status.success(),
        "{}",
        String::from_utf8_lossy(&said.stderr)
    );
    String::from_utf8_lossy(&said.stdout)
        .lines()
        .map(|line| {
            let words: Vec<&str> = line.split_whitespace().collect();
            let number = |at: usize| words[at].parse::<i64>().expect("a number");
            (
                words[0].to_owned(),
                number(1) as usize,
                [number(2), number(3), number(4)],
                [number(5), number(6), number(7)],
            )
        })
        .collect()
}

/// Every slide's video has the pictures the checker counted, and its rewind video has
/// the same ones the other way round.
fn every_picture_is_there(folder: &Path) {
    let deck = sample();
    let checked = check(&deck, &Signature::builtin());
    let frames: Vec<usize> = checked
        .slides
        .iter()
        .map(|slide| (slide.frames + slide.gap_frames) as usize)
        .collect();
    let mut videos = videos(folder);
    assert_eq!(videos.len(), 2 * frames.len());
    // By slide, the rewind video after the one it rewinds: a name begins with the
    // slide's number, and goes on with a digest of what is in the file.
    videos.sort_by_key(|video| (video.0[..2].to_owned(), video.0.ends_with("-back.mp4")));
    // Near, not equal: the rewind is the video encoded a second time.
    let near = |a: [i64; 3], b: [i64; 3]| (0..3).all(|part| (a[part] - b[part]).abs() <= 24);
    for (slide, pair) in videos.chunks(2).enumerate() {
        let (forwards, backwards) = (&pair[0], &pair[1]);
        assert!(backwards.0.ends_with("-back.mp4"), "{}", backwards.0);
        assert_eq!(forwards.1, frames[slide], "slide {}", slide + 1);
        assert_eq!(backwards.1, frames[slide], "slide {} rewound", slide + 1);
        assert!(
            near(forwards.2, backwards.3) && near(forwards.3, backwards.2),
            "slide {} rewound begins where it ends: {forwards:?} {backwards:?}",
            slide + 1
        );
    }
}

#[test]
#[ignore = "needs Manim"]
fn the_processor_and_a_graphics_card_make_the_same_videos() {
    let _alone = alone();
    let folder = folder("encoders");
    let mut by_processor = request(&folder, 360);
    by_processor.processor_only = true;
    by_processor.pdf = None;
    let report = Job::start(by_processor)
        .wait(|_| {})
        .expect("made by the processor");
    assert_eq!(report.encoder, "software");
    every_picture_is_there(&folder);

    // By a graphics card, if this computer has one that encodes; else this is the same
    // again, and says so.
    let mut by_card = request(&folder, 360);
    by_card.pdf = None;
    let report = Job::start(by_card)
        .wait(|_| {})
        .expect("made by whatever is there");
    eprintln!("the second website was encoded by {}", report.encoded_by());
    every_picture_is_there(&folder);
    let _ = fs::remove_dir_all(&folder);
}

#[test]
#[ignore = "needs Manim"]
fn a_deck_becomes_a_folder_that_any_web_host_serves() {
    let _alone = alone();
    let folder = folder("whole");
    let report = Job::start(request(&folder, 144))
        .wait(|_| {})
        .expect("the website is made");
    assert_eq!(report.slides, 6);
    assert!(report.pdf);
    for name in [
        "index.html",
        "player.js",
        "player.css",
        "deck.js",
        "slides.pdf",
        "README.md",
        "vercel.json",
        "icon.png",
    ] {
        assert!(folder.join(name).is_file(), "{name} is there");
    }
    assert!(
        !folder.join(".suit-new").exists(),
        "nothing half-made is left"
    );
    let videos = fs::read_dir(folder.join("videos")).unwrap().count();
    assert_eq!(videos, 12, "every slide forwards and backwards");

    let deck = fs::read_to_string(folder.join("deck.js")).unwrap();
    assert!(deck.contains("window.SUIT_DECK"));
    assert!(
        deck.contains("\"title\": \"Graph\""),
        "the slides keep their titles"
    );
    assert!(
        deck.contains("Welcome everyone."),
        "and their notes, when asked"
    );
    let index = fs::read_to_string(folder.join("index.html")).unwrap();
    assert!(index.contains("<title>Sample &lt;talk&gt;</title>"));
    let pdf = fs::read(folder.join("slides.pdf")).unwrap();
    assert!(pdf.starts_with(b"%PDF-"));

    // Exporting again replaces Suit's files and leaves the author's alone.
    fs::write(folder.join("README.md"), "mine").unwrap();
    fs::write(folder.join("videos").join("stale.mp4"), "old").unwrap();
    let mut again = request(&folder, 144);
    again.notes = false;
    again.pdf = None;
    Job::start(again).wait(|_| {}).expect("made again");
    assert_eq!(
        fs::read_to_string(folder.join("README.md")).unwrap(),
        "mine"
    );
    assert!(!folder.join("videos").join("stale.mp4").exists());
    assert!(!folder.join("slides.pdf").exists(), "no PDF was asked for");
    let deck = fs::read_to_string(folder.join("deck.js")).unwrap();
    assert!(!deck.contains("Welcome everyone."), "nor the notes");
    let _ = fs::remove_dir_all(&folder);
}

#[test]
#[ignore = "needs Manim"]
fn a_website_locked_with_a_password_gives_nothing_away_without_it() {
    let _alone = alone();
    let folder = folder("locked");
    let mut locked = request(&folder, 144);
    locked.password = Some("correct horse battery staple".to_owned());
    let report = Job::start(locked)
        .wait(|_| {})
        .expect("the website is made");
    assert!(report.locked);
    assert!(!folder.join("slides.pdf").exists());
    assert!(folder.join("slides.pdf.locked").is_file());
    let videos: Vec<String> = fs::read_dir(folder.join("videos"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(videos.len(), 12);
    assert!(
        videos.iter().all(|name| name.ends_with(".mp4.locked")),
        "{videos:?}"
    );

    // The title, the slides' titles and the notes are nowhere to be read.
    for name in ["index.html", "deck.js", "README.md"] {
        let text = fs::read_to_string(folder.join(name)).unwrap();
        for secret in ["Sample", "Graph", "Welcome everyone"] {
            assert!(!text.contains(secret), "{name} says {secret}");
        }
    }
    let deck_js = fs::read_to_string(folder.join("deck.js")).unwrap();
    assert!(lock::read_deck_js(&deck_js).is_some());

    // With the password, everything opens: the deck says where its videos are, and they
    // are the videos Manim made.
    let key = Lock::for_folder("correct horse battery staple", &folder).unwrap();
    let locked = lock::read_deck_js(&deck_js).unwrap();
    let sealed = base64_decode(&locked.deck);
    let shown = key.open(&sealed).expect("the deck opens with the password");
    let shown: serde_json::Value = serde_json::from_slice(&shown).unwrap();
    assert_eq!(shown["title"], "Sample <talk>");
    assert_eq!(shown["pdf"], "slides.pdf.locked");
    let first = shown["slides"][0]["video"].as_str().unwrap();
    let video = key.open(&fs::read(folder.join(first)).unwrap()).unwrap();
    assert_eq!(&video[4..8], b"ftyp", "an MP4");
    let pdf = key
        .open(&fs::read(folder.join("slides.pdf.locked")).unwrap())
        .unwrap();
    assert!(pdf.starts_with(b"%PDF-"));
    assert!(Lock::with_salt("wrong", [0; 16], 1).open(&sealed).is_none());

    // Exported again without a password, it is an ordinary website once more.
    Job::start(request(&folder, 144))
        .wait(|_| {})
        .expect("made again");
    assert!(folder.join("slides.pdf").is_file());
    assert!(!folder.join("slides.pdf.locked").exists());
    let readme = fs::read_to_string(folder.join("README.md")).unwrap();
    assert!(readme.starts_with("# Sample <talk>"), "{readme}");
    let _ = fs::remove_dir_all(&folder);
}

fn base64_decode(text: &str) -> Vec<u8> {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD
        .decode(text)
        .unwrap()
}

#[test]
#[ignore = "needs Manim"]
fn a_website_being_made_can_be_stopped() {
    let _alone = alone();
    let folder = folder("stopped");
    let job = Job::start(request(&folder, 1080));
    // Into the rendering, past starting Manim.
    let mut waited = 0;
    while !job.progress().doing.starts_with("Rendering") && waited < 600 {
        thread::sleep(Duration::from_millis(50));
        waited += 1;
    }
    thread::sleep(Duration::from_millis(500));
    job.stop();
    let outcome = job.wait(|_| {});
    assert_eq!(outcome.unwrap_err(), "Stopped.");
    assert!(!folder.exists(), "nothing was written, not even the folder");
    let _ = fs::remove_dir_all(&folder);
}
