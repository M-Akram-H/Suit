#!/usr/bin/env python3
"""Renders a Suit deck small with Manim and tiles frames of every slide into one picture,
so that a deck can be looked at before it is handed over.

    python3 preview.py DECK.suit.json [--out PICTURE.png] [--samples 3] [--height 270] [--keep]
    python3 preview.py DECK.suit.json --card     also the picture for its card in Suit's library

Each row is a slide; its pictures are taken evenly through the slide, the last one being
how the slide ends. Rendering is what manim-slides does for a real talk, only smaller:
formulas are typeset by LaTeX, so a formula LaTeX cannot read fails here too, with
LaTeX's message.

Needs Suit: its `suit-cli`, and the Python with Manim it draws with, which this script
runs itself again in (through `suit-cli python` for an installed Suit, so with the LaTeX
that came with it). Both are found by themselves, as suitdeck.py finds them. No screen is
needed.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))


def _have_manim():
    """Whether this Python renders: Manim and manim-slides, and PyAV and PIL, with which the
    pictures are cut out of the videos."""
    import importlib.util

    return all(importlib.util.find_spec(name) for name in ("manim", "manim_slides", "av", "PIL"))


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("deck")
    parser.add_argument("--out", help="where the picture goes (default: next to the deck, in a .preview.png)")
    parser.add_argument("--samples", type=int, default=3, help="pictures per slide")
    parser.add_argument("--height", type=int, default=270, help="pixel height to render at")
    parser.add_argument("--keep", action="store_true", help="keep the rendering folder")
    parser.add_argument("--card", action="store_true",
                        help="also write DECK.png, the picture of a deck in Suit's library: its first slide as it ends")
    args = parser.parse_args()

    from suitdeck import find_cli, suit_python

    if not _have_manim():
        if os.environ.get("SUIT_PREVIEW_AGAIN"):
            sys.exit("preview.py: the Python Suit uses has no Manim; `suit-cli doctor` says more.")
        python = suit_python()
        if python is None:
            sys.exit("preview.py: no Python with Manim was found. Install Suit (1.0 or newer), "
                     "or set SUIT_PYTHON to a Python with Manim and manim-slides.")
        again = dict(os.environ, SUIT_PREVIEW_AGAIN="1")
        command = [*python, str(Path(__file__).resolve()), *sys.argv[1:]]
        sys.exit(subprocess.run(command, env=again).returncode)

    cli = find_cli()
    if cli is None:
        sys.exit("preview.py: suit-cli was not found. Set SUIT_CLI, or install Suit.")
    deck = Path(args.deck).resolve()
    sheet_name = deck.name.replace(".suit.json", ".preview.png")
    # A deck in Suit's library has only its card beside it; the sheet goes where we are.
    out = Path(args.out).resolve() if args.out else (Path.cwd() if args.card else deck.parent) / sheet_name
    work = Path(tempfile.mkdtemp(prefix="suit-preview-"))
    try:
        script = work / "deck.py"
        made = subprocess.run(
            [*cli, "export", str(deck), "--height", str(args.height), "-o", str(script)],
            capture_output=True, text=True,
        )
        if made.returncode != 0:
            print((made.stdout + made.stderr).strip())
            sys.exit("preview.py: the deck has errors, so it was not rendered.")
        # Pictures are named from the deck's own folder, not from this one.
        text = script.read_text()
        text = re.sub(r"^config\.assets_dir = .*$", f"config.assets_dir = {str(deck.parent)!r}", text, flags=re.M)
        script.write_text(text)

        began = time.time()
        render = subprocess.run(
            [sys.executable, "-m", "manim_slides", "render", "deck.py", "Deck"],
            cwd=work, capture_output=True, text=True,
        )
        if render.returncode != 0 or not (work / "slides" / "Deck.json").is_file():
            lines = (render.stdout + render.stderr).strip().splitlines()
            print("\n".join(lines[-40:]))
            sys.exit("preview.py: Manim could not render the deck; what it said is above.")
        print(f"rendered in {time.time() - began:.0f} s")
        sheet(work / "slides" / "Deck.json", deck, out, max(1, args.samples))
        if args.card:
            card(work / "slides" / "Deck.json", deck.with_name(deck.name.replace(".suit.json", ".png")))
    finally:
        if args.keep:
            print("kept", work)
        else:
            shutil.rmtree(work, ignore_errors=True)


def sheet(slides_json, deck, out, samples):
    import av
    from PIL import Image, ImageDraw

    titles = [slide["title"] for slide in json.loads(deck.read_text())["slides"]]
    rendered = json.loads(slides_json.read_text())["slides"]
    root = slides_json.parent.parent
    rows = []
    for slide in rendered:
        with av.open(str(root / slide["file"])) as video:
            frames = [frame.to_image() for frame in video.decode(video=0)]
        if not frames:
            continue
        count = min(samples, len(frames))
        picks = [round((i + 1) * (len(frames) - 1) / count) for i in range(count)]
        rows.append([frames[i] for i in picks])
    width, height = rows[0][0].size
    label = 18
    picture = Image.new("RGB", (width * samples, (height + label) * len(rows)), "#202020")
    draw = ImageDraw.Draw(picture)
    for y, row in enumerate(rows):
        top = y * (height + label)
        title = titles[y] if y < len(titles) else ""
        draw.text((6, top + 3), f"slide {y + 1}: {title}", fill="#ffffff")
        for x, frame in enumerate(row):
            picture.paste(frame, (x * width, top + label))
            draw.rectangle([x * width, top + label, (x + 1) * width - 1, top + label + height - 1], outline="#555555")
    picture.save(out)
    print(f"wrote {out}  ({len(rows)} slides, {samples} pictures each, the last one as the slide ends)")


def card(slides_json, out):
    """The last picture of the first slide, as the library shows a piece or a template."""
    import av

    first = json.loads(slides_json.read_text())["slides"][0]
    with av.open(str(slides_json.parent.parent / first["file"])) as video:
        last = None
        for frame in video.decode(video=0):
            last = frame
    last.to_image().save(out)
    print(f"wrote {out}, the picture for its card in the library")


if __name__ == "__main__":
    main()
