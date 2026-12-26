# Memory and speed

What Suit does to use less memory, and why. **No library was replaced or added**: the Cargo
dependencies and the Python packages are the same. What changed is when some of them are
loaded, which memory allocator the Manim helper uses, and how long it is kept.

## What it comes to

Measured with the release build and the sample deck on Linux (8 cores, AMD graphics),
proportional set size, 45 seconds after starting, three runs each:

| | Before | After |
|---|---|---|
| Suit and its Manim helper, at work | 212 MB | 154 MB |
| The helper alone | 152 MB | 96 MB |
| Suit left alone for three minutes | 212 MB | 58 MB |

Figures on other systems will differ, mostly by the graphics driver.

## The Manim helper

Suit keeps a Python process with Manim imported, so that an edit is drawn quickly
([how it works](12-how-it-works.md)). It was the larger part of Suit's memory.

### Libraries loaded when first used

`import manim` also imports libraries that drawing most slides never touches.
`crates/render/src/server.py` puts stand-ins in their place while Manim is imported:

| Library | What Manim wants it for | What happens now | Why this way |
|---|---|---|---|
| SciPy (`scipy.spatial.transform`) | `Rotation.from_rotvec(…).as_matrix()`, to turn things | A few lines of NumPy do the same sum (Rodrigues' formula) | Loading one class brought in most of SciPy, some 40 MB, and it is used all the time, so loading it later would not have helped |
| networkx | `Graph` and `DiGraph` | Imported when a slide first has a graph | Most decks have none |
| PyAV (`av`) | Reading and writing video | Imported when first used | A preview writes no video |

A deck's own code is not affected: the stand-ins are taken out of Python's module table as
soon as Manim is imported, so `from scipy.spatial.transform import Rotation` written on a
slide gets SciPy itself.

Python's own `importlib.util.LazyLoader` was tried first. It saved nothing, because Manim
takes names out of these modules (`from x import y`), which loads them at once.

**What to watch when updating Manim.** The stand-ins depend on how Manim uses these three.
If a new version asks `space_ops` for more of `Rotation`, or uses networkx or `av` while
being imported in a way the stand-in cannot answer, the helper fails as it starts, or on
the first use. Run `cargo test -p suit-render -- --ignored` after changing Manim.

### The allocator

On Linux the helper runs with `PYTHONMALLOC=malloc`, the C library's allocator in place of
Python's. A recording makes and frees millions of small objects, and Python's allocator
stayed holding far more than was in use: replaying a session of the sample deck, the helper
ended at 144 MB with it and 115 MB without. When nothing has been asked for a moment, the
freed memory is handed back (`malloc_trim`). Setting `PYTHONMALLOC` yourself overrides this.

Lowering glibc's `MALLOC_MMAP_THRESHOLD_` saved more in the running app, but made looks at
the deck about one and a half times slower in the replay, so it is not set.

### Let go when idle

After three minutes with nothing to draw, the helper is ended. The next edit starts it
again, which takes a few tenths of a second longer than usual for the import (0.5 s here)
and the first look at the deck.

## Saved states were being copied

To start a look at a late slide without running the ones before it, the helper saves the
scene between slides, packed with `pickle`. Every probe script redefined the function
`pickle` refers to by name, so from the second script on packing failed, and each state was
silently kept as a full copy. It is now defined once per process (`probe.py`).

## Playing

- A moment in which nothing moves is painted once, not again for every frame of the clip.
- Release builds use thin link-time optimisation and one code generation unit: a smaller
  program (31 MB instead of 39 MB), at the price of a longer release build.
