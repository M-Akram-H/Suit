//! Manim as a sidecar process: the reference interpretation of the catalogue (spec §2).
//!
//! The editor never guesses what Manim would draw. It asks: a generated probe script runs
//! the deck with animations skipped and reports the outlines on scene after every step.

use std::{
    collections::BTreeMap,
    env,
    ffi::OsString,
    fmt, fs,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError},
    },
    thread,
    time::{Duration, Instant},
};

use serde::{Deserialize, de::DeserializeOwned};
use suit_check::Checked;
use suit_core::{Deck, NodeId, VarId};
use suit_sig::Signature;

/// The scene after every step of a deck, in deck order.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(from = "written::Snapshots")]
pub struct Snapshots {
    /// The first slide reported: the ones before it were not asked for.
    pub first: usize,
    pub steps: Vec<Snapshot>,
    /// Why the run stopped early, if it did; the steps before it are still valid.
    pub error: Option<String>,
    /// What was found odd on the way, without it stopping the run.
    pub remarks: Vec<Remark>,
}

/// Something about an object that Manim puts up with and its author would want to know.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct Remark {
    pub slide: usize,
    /// The step after which it was first seen.
    pub node: Option<NodeId>,
    pub var: VarId,
    /// `undefined`: some of the object's points are not numbers, and Manim draws none of it.
    /// `plot`: what a graph found out about its rule; the fields below say what.
    pub what: String,
    /// For a graph: the stretches it was asked to look at, and the ones it drew.
    #[serde(default)]
    pub asked: Vec<[f64; 2]>,
    #[serde(default)]
    pub pieces: Vec<[f64; 2]>,
    /// Whether those stretches were named, rather than being the width of the frame.
    #[serde(default)]
    pub chosen: bool,
    /// Whether the rule has no value somewhere on what it was asked to look at.
    #[serde(default)]
    pub missing: bool,
    /// Where it runs off to infinity, and the levels it settles on far out.
    #[serde(default)]
    pub vertical: Vec<f64>,
    #[serde(default)]
    pub horizontal: Vec<f64>,
}

#[derive(Clone, Debug)]
pub struct Snapshot {
    pub slide: usize,
    /// The command this is the state after; `None` for the state a slide starts in.
    pub node: Option<NodeId>,
    /// What is drawn, back to front.
    pub drawn: Vec<Drawn>,
    /// Where each named object is, whether or not it is on scene.
    pub boxes: BTreeMap<VarId, Bounds>,
    /// What each named object is made of, whether or not it is on scene.
    pub parts: BTreeMap<VarId, Arc<Part>>,
}

/// An object as Manim made it: what it is, in a few words, and its parts, which only
/// Manim knows. How many letters has a formula, and is the first part of a mapping the
/// oval or the elements?
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(from = "written::Part")]
pub struct Part {
    /// The words it shows in quotation marks (`“b”`), or what kind of thing it is.
    pub label: String,
    /// The parts by their numbers. `None` where the number stands for the object itself:
    /// Manim counts an object that has an outline of its own as its own first part.
    pub parts: Vec<Option<Part>>,
}

impl Part {
    /// The part at `path`; `Err` is how much of the path there is.
    pub fn at(&self, path: &[u32]) -> Result<&Part, usize> {
        let mut part = self;
        for (depth, &index) in path.iter().enumerate() {
            match part.parts.get(index as usize) {
                Some(Some(child)) => part = child,
                Some(None) => {}
                None => return Err(depth),
            }
        }
        Ok(part)
    }
}

/// What the probe writes, where that is not how it is kept.
mod written {
    use std::{collections::BTreeMap, sync::Arc};

    use serde::Deserialize;
    use suit_core::{NodeId, VarId};

    use super::{Bounds, Drawn, Remark};

    #[derive(Deserialize)]
    pub struct Snapshots {
        #[serde(default)]
        first: usize,
        steps: Vec<Snapshot>,
        error: Option<String>,
        #[serde(default)]
        remarks: Vec<Remark>,
        /// The make-ups there are, each once: most objects have the same after every step.
        #[serde(default)]
        trees: Vec<super::Part>,
    }

    #[derive(Deserialize)]
    struct Snapshot {
        slide: usize,
        node: Option<NodeId>,
        drawn: Vec<Drawn>,
        boxes: BTreeMap<VarId, Bounds>,
        /// Per object, which of the `trees` it is.
        #[serde(default)]
        parts: BTreeMap<VarId, usize>,
    }

    impl From<Snapshots> for super::Snapshots {
        fn from(written: Snapshots) -> super::Snapshots {
            let trees: Vec<Arc<super::Part>> = written.trees.into_iter().map(Arc::new).collect();
            let kept = |step: Snapshot| super::Snapshot {
                slide: step.slide,
                node: step.node,
                drawn: step.drawn,
                boxes: step.boxes,
                parts: step
                    .parts
                    .into_iter()
                    .filter_map(|(var, tree)| Some((var, trees.get(tree)?.clone())))
                    .collect(),
            };
            super::Snapshots {
                first: written.first,
                steps: written.steps.into_iter().map(kept).collect(),
                error: written.error,
                remarks: written.remarks,
            }
        }
    }

    /// An object without parts is written as its label alone.
    #[derive(Deserialize)]
    #[serde(untagged)]
    pub enum Part {
        Whole(String),
        Made(String, Vec<Option<super::Part>>),
    }

    impl From<Part> for super::Part {
        fn from(written: Part) -> super::Part {
            let (label, parts) = match written {
                Part::Whole(label) => (label, Vec::new()),
                Part::Made(label, parts) => (label, parts),
            };
            super::Part { label, parts }
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Bounds {
    /// `[left, bottom, right, top]` in scene units.
    pub rect: [f32; 4],
    pub on: bool,
}

/// One filled and stroked outline: a Manim vector object without its children.
#[derive(Clone, Debug, Deserialize)]
pub struct Drawn {
    /// The named objects this belongs to, each with the path from that object down to it.
    /// Not reported for the frames of a [`Clip`].
    #[serde(default)]
    pub owners: Vec<(VarId, Vec<u32>)>,
    pub paths: Vec<Outline>,
    /// RGBA, each in `0..=1`.
    pub fill: [f32; 4],
    pub stroke: [f32; 4],
    /// In Manim's stroke units: hundredths of a scene unit at the default frame size.
    pub stroke_width: f32,
    /// Set for a picture, which is drawn from its pixels and has no outline.
    #[serde(default)]
    pub picture: Option<Picture>,
}

/// A picture on the scene.
#[derive(Clone, Debug, Deserialize)]
pub struct Picture {
    /// The file Manim wrote its pixels to. It says which picture this is; the pixels
    /// themselves are in `png`, because the file goes when that Manim does.
    pub file: PathBuf,
    /// Where its top left, top right and bottom left corners are, in scene units.
    pub corners: [[f32; 2]; 3],
    /// From 0, not there, to 1.
    pub opacity: f32,
    /// The pixels, as a PNG file's contents. Empty if the file could not be read.
    #[serde(skip)]
    pub png: Arc<Vec<u8>>,
}

/// Reads the pixels of every picture in `drawn`, each file once.
fn load_pictures<'d>(drawn: impl Iterator<Item = &'d mut Drawn>) {
    let mut read: BTreeMap<PathBuf, Arc<Vec<u8>>> = BTreeMap::new();
    for picture in drawn.filter_map(|drawn| drawn.picture.as_mut()) {
        let png = read
            .entry(picture.file.clone())
            .or_insert_with(|| Arc::new(fs::read(&picture.file).unwrap_or_default()));
        picture.png = png.clone();
    }
}

/// What a probe reports, once whatever it points to on disk has been read.
trait Loaded {
    fn load(&mut self);
}

impl Loaded for Snapshots {
    fn load(&mut self) {
        load_pictures(self.steps.iter_mut().flat_map(|step| &mut step.drawn));
    }
}

impl Loaded for Clip {
    fn load(&mut self) {
        load_pictures(self.pool.iter_mut());
    }
}

/// A chain of cubic Bézier curves: the start point, then three points per curve.
#[derive(Clone, Debug, Deserialize)]
pub struct Outline {
    pub points: Vec<[f32; 2]>,
    pub closed: bool,
}

/// One slide as Manim plays it: what is drawn in every frame.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Clip {
    /// Every distinct outline that occurs. Most are drawn in many frames.
    #[serde(default)]
    pub pool: Vec<Drawn>,
    /// Per frame, the outlines drawn, back to front, as indices into `pool`.
    #[serde(default)]
    pub frames: Vec<Vec<u32>>,
    /// For each step of the slide, in order: the frame after its last one.
    #[serde(default)]
    pub marks: Vec<(NodeId, u32)>,
    /// Why the run stopped early, if it did.
    pub error: Option<String>,
}

impl Clip {
    /// The first of the run of like frames that `index` is in. While nothing moves, as
    /// in a `Wait`, frame after frame draws the same outlines: one picture does for them.
    pub fn still_since(&self, index: usize) -> usize {
        let Some(shown) = self.frames.get(index) else {
            return index;
        };
        let other = self.frames[..index]
            .iter()
            .rposition(|frame| frame != shown);
        other.map_or(0, |other| other + 1)
    }

    /// What is drawn in frame `index`, back to front.
    pub fn frame(&self, index: usize) -> impl Iterator<Item = &Drawn> {
        let drawn = self.frames.get(index).map_or(&[][..], Vec::as_slice);
        drawn
            .iter()
            .filter_map(|&outline| self.pool.get(outline as usize))
    }
}

impl Snapshots {
    /// The state after `node`, or the state `slide` starts in when `node` is `None`.
    pub fn find(&self, slide: usize, node: Option<NodeId>) -> Option<&Snapshot> {
        self.steps
            .iter()
            .find(|step| step.slide == slide && step.node == node)
    }

    /// The last state recorded for `slide`: what it rests on.
    pub fn last_of(&self, slide: usize) -> Option<&Snapshot> {
        self.steps.iter().rev().find(|step| step.slide == slide)
    }
}

/// Where Python is, and a directory to run it in.
#[derive(Clone, Debug)]
pub struct Sidecar {
    python: PathBuf,
    work: PathBuf,
    /// Where the programs of a LaTeX that came with Suit are, to be found before any other.
    tex: Option<PathBuf>,
    /// Whether `python` is the one that came with Suit, which is to see nothing of what the
    /// environment says of other Pythons.
    own_python: bool,
    /// Where the libraries are that came with Suit's Python for the parts of Manim written
    /// in C, Cairo and Pango and what they use, to be found before the system's. Only the
    /// AppImage has them; a Fedora package takes the system's.
    libraries: Option<PathBuf>,
    /// The font settings that came with those libraries, for a system that has none of its
    /// own (a container, say), where Fontconfig would otherwise complain.
    fonts: Option<PathBuf>,
}

/// What an installed Suit brings with it: a Python with Manim and everything Manim needs,
/// and a LaTeX for its formulas. Neither is installed for the whole computer, and nothing
/// else uses them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bundled {
    pub python: Option<PathBuf>,
    /// The folder with `latex` and `dvisvgm` in it.
    pub tex: Option<PathBuf>,
}

impl Bundled {
    /// What came with the program that is running.
    pub fn here() -> Bundled {
        let programs = env::current_exe()
            .ok()
            .and_then(|exe| exe.canonicalize().ok().or(Some(exe)))
            .and_then(|exe| exe.parent().map(Path::to_path_buf));
        programs.map_or_else(Bundled::default, |programs| {
            Bundled::next_to(&programs, cfg!(windows))
        })
    }

    /// What came with a program in `programs`. On Windows Suit's setup puts it in the
    /// program's own folder; a Linux package puts it under `lib64/suit` (or `lib/suit`)
    /// beside the `bin` the program is in; Suit.app on a Mac has it in `Resources`, beside
    /// the `MacOS` the program is in; a folder of its own has it next to the program.
    pub fn next_to(programs: &Path, windows: bool) -> Bundled {
        let homes = [
            programs.to_path_buf(),
            programs.join("../lib64/suit"),
            programs.join("../lib/suit"),
            programs.join("../Resources"),
        ];
        let (python, tex): (&str, &[&str]) = match windows {
            true => ("python/python.exe", &["TinyTeX/bin/windows"]),
            // TeX Live names its programs' folder after the system they are made for.
            false => (
                "python/bin/python3",
                &["TinyTeX/bin/x86_64-linux", "TinyTeX/bin/universal-darwin"],
            ),
        };
        // The folder is written out in full, but not what is in it: a Python is often a
        // link to another, which runs as another Python where it is.
        let found = |inside: &[&str], is: fn(&Path) -> bool| {
            homes
                .iter()
                .filter_map(|home| home.canonicalize().ok())
                .flat_map(|home| inside.iter().map(move |inside| plain(home.join(inside))))
                .find(|path| is(path))
        };
        Bundled {
            python: found(&[python], Path::is_file),
            tex: found(tex, Path::is_dir),
        }
    }
}

/// Why a run produced nothing.
#[derive(Clone, Debug, PartialEq)]
pub enum Failure {
    /// Its result was no longer wanted, so Manim was told to stop.
    Abandoned,
    /// Manim was still busy after this long, and was stopped.
    TooSlow(Duration),
    /// Anything else, in words.
    Broken(String),
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Failure::Abandoned => f.write_str("Stopped."),
            Failure::TooSlow(limit) => write!(
                f,
                "Manim was still busy after {} seconds, so it was stopped.",
                limit.as_secs()
            ),
            Failure::Broken(reason) => f.write_str(reason),
        }
    }
}

impl From<String> for Failure {
    fn from(reason: String) -> Failure {
        Failure::Broken(reason)
    }
}

/// How long a run may take, and whether anyone still wants its result. Manim is stopped as
/// soon as either says so.
#[derive(Clone, Copy)]
pub struct Watch<'a> {
    pub limit: Duration,
    pub wanted: &'a dyn Fn() -> bool,
}

impl Watch<'static> {
    /// Waits ten minutes, whatever happens.
    pub fn patient() -> Watch<'static> {
        Watch {
            limit: Duration::from_secs(600),
            wanted: &|| true,
        }
    }
}

static RUNS: AtomicU64 = AtomicU64::new(0);

/// A name no other run or server has, in this process or another.
fn unique() -> String {
    format!(
        "{}-{}",
        std::process::id(),
        RUNS.fetch_add(1, Ordering::Relaxed)
    )
}

/// What `server.py` should say.
const SERVER: &str = include_str!("server.py");

/// Files of ours this old were left behind by a Suit that was closed while Manim ran.
const STALE: Duration = Duration::from_secs(24 * 60 * 60);

/// How often a run in progress is asked whether it is still wanted.
const GLANCE: Duration = Duration::from_millis(20);

/// How long Manim gets to stop by itself once told to, before it is stopped by force.
const GRACE: Duration = Duration::from_secs(3);

/// The files of one probe run; removed again when this is dropped.
struct Run {
    script: PathBuf,
    result: PathBuf,
}

impl Drop for Run {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.script);
        let _ = fs::remove_file(&self.result);
    }
}

impl Run {
    /// What the script wrote, if it got far enough to write anything.
    fn read<T: DeserializeOwned>(&self) -> Option<Result<T, Failure>> {
        let json = fs::read_to_string(&self.result).ok()?;
        let parsed = serde_json::from_str(&json);
        Some(parsed.map_err(|e| Failure::Broken(format!("unreadable probe result: {e}"))))
    }
}

/// Where a Python environment keeps its interpreter, and what Python is called where
/// nothing better is known. Windows has its own answer to both.
const IN_ENVIRONMENT: &str = if cfg!(windows) {
    "Scripts/python.exe"
} else {
    "bin/python"
};
const ANY_PYTHON: &str = if cfg!(windows) { "python" } else { "python3" };

/// The systems that keep a person's things in different places.
#[derive(Clone, Copy, Debug, PartialEq)]
enum System {
    Windows,
    Mac,
    /// Linux and the other systems that follow freedesktop.org's rules.
    Other,
}

impl System {
    const HERE: System = if cfg!(windows) {
        System::Windows
    } else if cfg!(target_os = "macos") {
        System::Mac
    } else {
        System::Other
    };
}

/// The folder an installed Suit keeps what is its own in, for whoever is using it:
/// `~/.local/share/suit` (or under `$XDG_DATA_HOME`), on Windows `%LOCALAPPDATA%\Suit`,
/// and on a Mac `~/Library/Application Support/Suit`. The Manim that Suit 0.1's set-up
/// installed lives there, in `venv`.
pub fn own_folder() -> Option<PathBuf> {
    own_folder_in(System::HERE, |variable| env::var_os(variable))
}

/// The same, worked out from the environment variables `set` gives.
fn own_folder_in(system: System, set: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let under = |variable: &str| set(variable).map(PathBuf::from);
    match system {
        System::Windows => under("LOCALAPPDATA").map(|local| local.join("Suit")),
        System::Mac => under("HOME").map(|home| home.join("Library/Application Support/Suit")),
        System::Other => under("XDG_DATA_HOME")
            .filter(|shared| shared.is_absolute())
            .or_else(|| under("HOME").map(|home| home.join(".local/share")))
            .map(|shared| shared.join("suit")),
    }
}

/// The folder Manim is run in, where what it makes once is kept for the next time:
/// `~/.cache/suit` (or under `$XDG_CACHE_HOME`), on a Mac `~/Library/Caches/Suit`, and on
/// Windows in Suit's own folder.
fn cache_folder_in(system: System, set: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let under = |variable: &str| set(variable).map(PathBuf::from);
    let cache = match system {
        System::Mac => under("HOME").map(|home| home.join("Library/Caches/Suit")),
        _ => under("XDG_CACHE_HOME")
            .or_else(|| under("HOME").map(|home| home.join(".cache")))
            .map(|cache| cache.join("suit")),
    };
    cache.or_else(|| own_folder_in(system, set).map(|own| own.join("cache")))
}

/// A path the way people write it. On Windows a path that has been made whole starts
/// with `\\?\`, which reads badly and which not every program takes.
pub fn plain(path: PathBuf) -> PathBuf {
    match cfg!(windows) {
        true => without_the_long_form(path),
        false => path,
    }
}

fn without_the_long_form(path: PathBuf) -> PathBuf {
    match path.to_str().and_then(|text| text.strip_prefix(r"\\?\")) {
        // A path on another computer is written differently, and is left as it is.
        Some(usual) if !usual.starts_with("UNC") => PathBuf::from(usual),
        _ => path,
    }
}

impl Sidecar {
    /// Looks for a Python that has Manim: `$SUIT_PYTHON`; then the one that came with Suit;
    /// then a `.venv` in `near` or any directory above it (or above the working directory),
    /// which is how Suit is run from its source; then the one Suit 0.1's set-up made for
    /// this person; then any Python. A LaTeX that came with Suit is used before any other,
    /// unless `SUIT_LATEX` is `system`: the one the system has then, for formulas that need
    /// more than the one that came with Suit has, and which cannot be added to it (it is
    /// inside an AppImage).
    pub fn locate(near: &Path) -> Sidecar {
        Sidecar::locate_with(near, Bundled::here())
    }

    /// The same, with `bundled` for what came with Suit.
    pub fn locate_with(near: &Path, bundled: Bundled) -> Sidecar {
        let from_env = env::var_os("SUIT_PYTHON").map(PathBuf::from);
        let own_python = from_env.is_none() && bundled.python.is_some();
        let starts = [Some(near.to_path_buf()), env::current_dir().ok()];
        let from_venv = starts.into_iter().flatten().find_map(|start| {
            let start = plain(start.canonicalize().unwrap_or(start));
            start
                .ancestors()
                .map(|dir| dir.join(".venv").join(IN_ENVIRONMENT))
                .find(|python| python.is_file())
        });
        let set_up = own_folder()
            .map(|own| own.join("venv").join(IN_ENVIRONMENT))
            .filter(|python| python.is_file());
        let python = from_env
            .or(bundled.python)
            .or(from_venv)
            .or(set_up)
            .unwrap_or_else(|| PathBuf::from(ANY_PYTHON));

        // Manim caches typeset formulas under the working directory, so a stable one makes
        // every run after the first much faster.
        let cache = cache_folder_in(System::HERE, |variable| env::var_os(variable))
            .unwrap_or_else(|| env::temp_dir().join("suit"));
        let system_latex = env::var("SUIT_LATEX").is_ok_and(|which| which == "system");
        let home = python
            .parent()
            .and_then(Path::parent)
            .map(Path::to_path_buf);
        let libraries = home
            .as_ref()
            .map(|home| home.join("lib/native"))
            .filter(|libraries| own_python && !cfg!(windows) && libraries.is_dir());
        let fonts = home
            .map(|home| home.join("etc/fonts/fonts.conf"))
            .filter(|fonts| libraries.is_some() && fonts.is_file())
            .filter(|_| env::var_os("FONTCONFIG_FILE").is_none())
            .filter(|_| !Path::new("/etc/fonts/fonts.conf").exists());
        Sidecar {
            python,
            work: cache,
            tex: bundled.tex.filter(|_| !system_latex),
            own_python,
            libraries,
            fonts,
        }
    }

    /// A command that runs this Python, with the LaTeX that came with Suit found first, a
    /// Python that came with Suit seeing nothing of other Pythons but the libraries that
    /// came with it, and on Windows no window of its own.
    pub fn command(&self) -> Command {
        let mut command = Command::new(&self.python);
        let first = |variable: &str, folder: &Path| {
            let before = env::var_os(variable).unwrap_or_default();
            let rest = env::split_paths(&before).filter(|path| !path.as_os_str().is_empty());
            env::join_paths(std::iter::once(folder.to_path_buf()).chain(rest)).ok()
        };
        if let Some(joined) = self.tex.as_deref().and_then(|tex| first("PATH", tex)) {
            command.env("PATH", joined);
        }
        let libraries = self.libraries.as_deref();
        if let Some(joined) = libraries.and_then(|native| first("LD_LIBRARY_PATH", native)) {
            command.env("LD_LIBRARY_PATH", joined);
        }
        if let Some(fonts) = &self.fonts {
            command.env("FONTCONFIG_FILE", fonts);
        }
        if self.own_python {
            // What it runs was compiled when Suit was built; anything it wrote next to it
            // would break the signature of Suit.app on a Mac.
            command
                .env_remove("PYTHONHOME")
                .env_remove("PYTHONPATH")
                .env_remove("PYTHONSTARTUP")
                .env("PYTHONDONTWRITEBYTECODE", "1");
        }
        // A program with a window of its own would otherwise have Windows open a black
        // one next to it for every Python it starts.
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(NO_WINDOW);
        }
        command
    }

    /// Where the programs of the LaTeX that came with Suit are, if one did.
    pub fn tex(&self) -> Option<&Path> {
        self.tex.as_deref()
    }

    /// What to do where there is no Manim to run, said for the system this is.
    fn how_to_get_manim() -> &'static str {
        if cfg!(windows) {
            "Suit's setup brings Manim with it: install Suit again, or name a Python that \
             has Manim in SUIT_PYTHON."
        } else if cfg!(target_os = "macos") {
            "Suit.app brings Manim with it: drag it from Suit's disk image into Applications \
             again (or, from Suit's source, start Suit with run.sh), or name a Python that \
             has Manim in SUIT_PYTHON."
        } else {
            "Suit's package brings Manim with it: install it again (or, from Suit's source, \
             start Suit with run.sh), or name a Python that has Manim in SUIT_PYTHON."
        }
    }

    pub fn python(&self) -> &Path {
        &self.python
    }

    /// The folder Manim is run in, where what it makes once is kept for the next time.
    pub fn work(&self) -> &Path {
        &self.work
    }

    /// The same, with another Python: one that is known to have Manim, or, in a test, one
    /// that is known not to.
    pub fn with_python(mut self, python: PathBuf) -> Sidecar {
        self.python = python;
        self.libraries = None;
        self.fonts = None;
        self
    }

    /// Says what a failure means where that is known, in place of what Python said.
    pub fn explain(&self, failure: Failure) -> Failure {
        match failure {
            // The commonest way for this to go wrong: Suit was started somewhere other
            // than where Manim was installed, and found a Python that knows nothing of it.
            Failure::Broken(reason) if reason.contains("No module named 'manim'") => {
                Failure::Broken(format!(
                    "{} has no Manim. {}",
                    self.python.display(),
                    Sidecar::how_to_get_manim()
                ))
            }
            other => other,
        }
    }

    /// Writes a probe script into the working directory.
    fn prepare(&self, script: String) -> Result<Run, String> {
        fs::create_dir_all(&self.work)
            .map_err(|e| format!("cannot create {}: {e}", self.work.display()))?;
        let id = unique();
        let run = Run {
            script: self.work.join(format!("probe-{id}.py")),
            result: self.work.join(format!("probe-{id}.json")),
        };
        fs::write(&run.script, script)
            .map_err(|e| format!("cannot write {}: {e}", run.script.display()))?;
        Ok(run)
    }

    /// Removes what earlier runs left behind in the working directory.
    fn sweep(&self) {
        let Ok(entries) = fs::read_dir(&self.work) else {
            return;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let ours = ["probe-", "server-", "texts-", "own-", "render-"]
                .iter()
                .any(|prefix| name.starts_with(prefix));
            let age = entry.metadata().and_then(|meta| meta.modified());
            let old = age.is_ok_and(|at| at.elapsed().is_ok_and(|age| age > STALE));
            if ours && old {
                let path = entry.path();
                let _ = match path.is_dir() {
                    true => fs::remove_dir_all(path),
                    false => fs::remove_file(path),
                };
            }
        }
    }

    /// Starts a Python that imports Manim once and then waits for probe scripts.
    fn serve(&self) -> Result<Server, String> {
        fs::create_dir_all(&self.work)
            .map_err(|e| format!("cannot create {}: {e}", self.work.display()))?;
        self.sweep();
        let id = unique();
        let script = self.work.join("server.py");
        let log = self.work.join(format!("server-{id}.log"));
        let own = self.work.join(format!("own-{id}"));
        // Another Suit may be starting its Python on this very file: replace it whole or
        // not at all.
        if fs::read_to_string(&script).ok().as_deref() != Some(SERVER) {
            let fresh = self.work.join(format!("server-{id}.py"));
            fs::write(&fresh, SERVER)
                .and_then(|()| fs::rename(&fresh, &script))
                .map_err(|e| format!("cannot write {}: {e}", script.display()))?;
        }
        let errors =
            fs::File::create(&log).map_err(|e| format!("cannot write {}: {e}", log.display()))?;
        let mut python = self.command();
        // This Python is kept running, and a recording makes and frees millions of small
        // objects: its own allocator is left holding almost twice what is in use, where
        // the C library's hands it back (see `server.py`).
        if cfg!(target_os = "linux") && env::var_os("PYTHONMALLOC").is_none() {
            python.env("PYTHONMALLOC", "malloc");
        }
        // Unbuffered, so that answers arrive when they are given; and reading and writing
        // UTF-8 whatever the system's own habit is, or a name with an accent in a path
        // would arrive as something else on Windows.
        python
            .args(["-u", "-X", "utf8"])
            .arg(&script)
            .arg(&own)
            .current_dir(&self.work)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(errors);
        let mut child = python.spawn().map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => format!(
                "There is no Python here to run Manim with ({} was not found). {}",
                self.python.display(),
                Sidecar::how_to_get_manim()
            ),
            _ => format!("cannot run {}: {e}", self.python.display()),
        })?;
        let requests = child.stdin.take();
        let output = BufReader::new(child.stdout.take().expect("stdout was piped"));
        // Reading happens on a thread of its own, so that waiting for a reply can be given
        // up. The thread ends when the process closes its output.
        let (answered, replies) = mpsc::channel();
        thread::spawn(move || {
            for line in output.lines().map_while(Result::ok) {
                if line.starts_with(REPLY) && answered.send(()).is_err() {
                    return;
                }
            }
        });
        Ok(Server {
            child,
            requests,
            replies,
            log,
            own,
            usable: true,
        })
    }
}

fn last_line(text: &str) -> &str {
    text.lines()
        .rev()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("no output")
}

/// A Python process with Manim already imported (`server.py`).
struct Server {
    child: Child,
    /// `None` once the process has been told there is nothing more to do.
    requests: Option<ChildStdin>,
    /// One message per request answered.
    replies: Receiver<()>,
    /// Where the process's error output goes.
    log: PathBuf,
    /// The process's own directory, for typeset text and the pixels of pictures.
    own: PathBuf,
    /// False once the process is gone or had to be stopped by force.
    usable: bool,
}

/// Marks the one line of output that answers a request.
const REPLY: char = '\u{1e}';
/// Starts a line of input that takes a request back.
const CANCEL: char = '\u{18}';

impl Server {
    fn say(&mut self, line: &str) -> bool {
        let Some(requests) = &mut self.requests else {
            return false;
        };
        let sent = requests
            .write_all(line.as_bytes())
            .and_then(|()| requests.flush());
        sent.is_ok()
    }

    /// Runs one script to completion, or until `watch` has had enough.
    fn run(&mut self, run: &Run, watch: Watch) -> Result<(), Failure> {
        let script = run.script.display().to_string();
        if !self.say(&format!("{script}\t{}\n", run.result.display())) {
            return Err(self.gone());
        }
        let started = Instant::now();
        loop {
            match self.replies.recv_timeout(GLANCE) {
                Ok(()) => return Ok(()),
                Err(RecvTimeoutError::Disconnected) => return Err(self.gone()),
                Err(RecvTimeoutError::Timeout) => {}
            }
            let failure = match ((watch.wanted)(), started.elapsed() > watch.limit) {
                (false, _) => Failure::Abandoned,
                (true, true) => Failure::TooSlow(watch.limit),
                (true, false) => continue,
            };
            // Ask nicely first: a script notices between two steps or two frames, and a
            // process that stops by itself can be used again.
            let asked = self.say(&format!("{CANCEL}{script}\n"));
            if !asked || self.replies.recv_timeout(GRACE).is_err() {
                self.usable = false;
                let _ = self.child.kill();
            }
            return Err(failure);
        }
    }

    /// Why the process is no longer there, from the end of its error output.
    fn gone(&mut self) -> Failure {
        self.usable = false;
        let log = fs::read_to_string(&self.log).unwrap_or_default();
        Failure::Broken(format!("Manim did not run: {}", last_line(&log)))
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        // With its input closed the process leaves by itself, between two writes rather
        // than in the middle of one.
        self.requests = None;
        let patience = Instant::now();
        while self.usable && patience.elapsed() < Duration::from_millis(500) {
            if matches!(self.child.try_wait(), Ok(Some(_)) | Err(_)) {
                break;
            }
            thread::sleep(Duration::from_millis(10));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_file(&self.log);
        let _ = fs::remove_dir_all(&self.own);
    }
}

/// Probes decks on a Python it keeps running, so that only the first probe pays for
/// importing Manim. The process is started on first use and restarted if it dies.
pub struct Prober {
    sidecar: Sidecar,
    server: Option<Server>,
}

impl Prober {
    pub fn new(sidecar: Sidecar) -> Prober {
        Prober {
            sidecar,
            server: None,
        }
    }

    /// Lets the Python process go, with all it holds; the next probe starts another.
    pub fn rest(&mut self) {
        self.server = None;
    }

    /// The Python process in use, if one has been started and is still there.
    pub fn process(&self) -> Option<u32> {
        self.server.as_ref().map(|server| server.child.id())
    }

    /// The scene after every step of the deck.
    pub fn probe(
        &mut self,
        deck: &Deck,
        sig: &Signature,
        checked: &Checked,
        watch: Watch,
    ) -> Result<Snapshots, Failure> {
        let last = deck.slides.len().saturating_sub(1);
        self.probe_slides(deck, sig, checked, 0, last, watch)
    }

    /// The scene after every step of the slides from number `have` to number `last`. The
    /// Python process remembers what the scene was like before every slide it has run, so
    /// this takes as long as those slides do, not as long as the deck up to them.
    pub fn probe_slides(
        &mut self,
        deck: &Deck,
        sig: &Signature,
        checked: &Checked,
        have: usize,
        last: usize,
        watch: Watch,
    ) -> Result<Snapshots, Failure> {
        let script = suit_codegen::probe_slides(deck, sig, checked, have, last);
        self.run(script, watch)
    }

    /// Slide `slide` as Manim plays it, frame for frame. Takes about as long as the slide
    /// is complicated, typically a second or two.
    pub fn probe_frames(
        &mut self,
        deck: &Deck,
        sig: &Signature,
        checked: &Checked,
        slide: usize,
        watch: Watch,
    ) -> Result<Clip, Failure> {
        self.run(suit_codegen::probe_frames(deck, sig, checked, slide), watch)
    }

    fn run<T: DeserializeOwned + Loaded>(
        &mut self,
        script: String,
        watch: Watch,
    ) -> Result<T, Failure> {
        let run = self.sidecar.prepare(script)?;
        let server = match &mut self.server {
            Some(server) => server,
            None => self.server.insert(self.sidecar.serve()?),
        };
        let outcome = server.run(&run, watch);
        if !server.usable {
            self.server = None;
        }
        outcome.map_err(|failure| self.sidecar.explain(failure))?;
        let nothing = || Failure::Broken("Manim produced no result for this deck.".to_owned());
        let mut result: T = run.read().unwrap_or_else(|| Err(nothing()))?;
        // While the Manim that wrote them is certainly still there.
        result.load();
        Ok(result)
    }
}

#[cfg(test)]
mod places {
    use super::*;

    #[test]
    fn what_came_with_suit_is_found_where_each_installer_puts_it() {
        let root = env::temp_dir().join(format!("suit-bundled-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let file = |path: &str| {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, "").unwrap();
        };
        let found = |programs: &str, windows: bool| {
            let found = Bundled::next_to(&root.join(programs), windows);
            let inside = |path: Option<PathBuf>| {
                let root = root.canonicalize().unwrap();
                path.map(|path| path.strip_prefix(&root).unwrap().to_path_buf())
            };
            (inside(found.python), inside(found.tex))
        };
        // Windows: next to suit.exe.
        file("windows/suit.exe");
        file("windows/python/python.exe");
        file("windows/TinyTeX/bin/windows/latex.exe");
        assert_eq!(
            found("windows", true),
            (
                Some(PathBuf::from("windows/python/python.exe")),
                Some(PathBuf::from("windows/TinyTeX/bin/windows"))
            )
        );
        // A Fedora package: /usr/bin/suit, and /usr/lib64/suit; the LaTeX is the system's.
        file("usr/bin/suit");
        file("usr/lib64/suit/python/bin/python3");
        assert_eq!(
            found("usr/bin", false),
            (
                Some(PathBuf::from("usr/lib64/suit/python/bin/python3")),
                None
            )
        );
        // Suit.app on a Mac: Contents/MacOS, and Contents/Resources.
        file("Suit.app/Contents/MacOS/suit");
        file("Suit.app/Contents/Resources/python/bin/python3");
        file("Suit.app/Contents/Resources/TinyTeX/bin/universal-darwin/latex");
        assert_eq!(
            found("Suit.app/Contents/MacOS", false),
            (
                Some(PathBuf::from(
                    "Suit.app/Contents/Resources/python/bin/python3"
                )),
                Some(PathBuf::from(
                    "Suit.app/Contents/Resources/TinyTeX/bin/universal-darwin"
                ))
            )
        );
        // Nothing came with a Suit built from its source.
        file("target/debug/suit");
        assert_eq!(found("target/debug", false), (None, None));

        // What came with it is used before a .venv, and the LaTeX is put first.
        let bundled = Bundled::next_to(&root.join("windows"), true);
        let sidecar = Sidecar::locate_with(&root, bundled.clone());
        if env::var_os("SUIT_PYTHON").is_none() {
            assert_eq!(Some(sidecar.python().to_path_buf()), bundled.python);
            let command = sidecar.command();
            let path = command.get_envs().find(|(name, _)| *name == "PATH");
            let first = path
                .and_then(|(_, value)| value)
                .and_then(|value| env::split_paths(value).next());
            assert_eq!(first, bundled.tex);
        }

        // The AppImage: usr/bin and usr/lib/suit, and in its Python the libraries Cairo
        // and Pango are, which that Python finds first.
        file("appimage/usr/bin/suit");
        file("appimage/usr/lib/suit/python/bin/python3");
        file("appimage/usr/lib/suit/python/lib/native/libpango-1.0.so.0");
        file("appimage/usr/lib/suit/TinyTeX/bin/x86_64-linux/latex");
        let bundled = Bundled::next_to(&root.join("appimage/usr/bin"), false);
        let sidecar = Sidecar::locate_with(&root, bundled.clone());
        if env::var_os("SUIT_PYTHON").is_none() && cfg!(unix) {
            let command = sidecar.command();
            let libraries = command
                .get_envs()
                .find(|(name, _)| *name == "LD_LIBRARY_PATH")
                .and_then(|(_, value)| value)
                .and_then(|value| env::split_paths(value).next());
            let native = root.join("appimage/usr/lib/suit/python/lib/native");
            assert_eq!(libraries, Some(plain(native.canonicalize().unwrap())));
            let other = sidecar.with_python(PathBuf::from("python3")).command();
            assert!(other.get_envs().all(|(name, _)| name != "LD_LIBRARY_PATH"));
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn an_installed_suit_keeps_its_own_things_where_the_system_says() {
        let with = |pairs: &'static [(&'static str, &'static str)]| {
            move |variable: &str| {
                let found = pairs.iter().find(|(name, _)| *name == variable);
                found.map(|(_, value)| OsString::from(value))
            }
        };
        let home = with(&[("HOME", "/home/ada")]);
        assert_eq!(
            own_folder_in(System::Other, home),
            Some(PathBuf::from("/home/ada/.local/share/suit"))
        );
        let moved = with(&[("HOME", "/home/ada"), ("XDG_DATA_HOME", "/data")]);
        assert_eq!(
            own_folder_in(System::Other, moved),
            Some(PathBuf::from("/data/suit"))
        );
        // A relative one is to be ignored, the standard says.
        let wrong = with(&[("HOME", "/home/ada"), ("XDG_DATA_HOME", "data")]);
        assert_eq!(
            own_folder_in(System::Other, wrong),
            Some(PathBuf::from("/home/ada/.local/share/suit"))
        );
        let windows = with(&[("LOCALAPPDATA", r"C:\Users\ada\AppData\Local")]);
        assert_eq!(
            own_folder_in(System::Windows, windows),
            Some(PathBuf::from(r"C:\Users\ada\AppData\Local").join("Suit"))
        );
        assert_eq!(own_folder_in(System::Other, with(&[])), None);
        // A Mac keeps it in the Library, whatever freedesktop.org's variables say.
        let mac = with(&[("HOME", "/Users/ada"), ("XDG_DATA_HOME", "/data")]);
        assert_eq!(
            own_folder_in(System::Mac, mac),
            Some(PathBuf::from("/Users/ada/Library/Application Support/Suit"))
        );
    }

    #[test]
    fn manim_runs_where_the_system_keeps_caches() {
        let with = |pairs: &'static [(&'static str, &'static str)]| {
            move |variable: &str| {
                let found = pairs.iter().find(|(name, _)| *name == variable);
                found.map(|(_, value)| OsString::from(value))
            }
        };
        let home = with(&[("HOME", "/home/ada")]);
        assert_eq!(
            cache_folder_in(System::Other, home),
            Some(PathBuf::from("/home/ada/.cache/suit"))
        );
        let moved = with(&[("HOME", "/home/ada"), ("XDG_CACHE_HOME", "/cache")]);
        assert_eq!(
            cache_folder_in(System::Other, moved),
            Some(PathBuf::from("/cache/suit"))
        );
        let mac = with(&[("HOME", "/Users/ada"), ("XDG_CACHE_HOME", "/cache")]);
        assert_eq!(
            cache_folder_in(System::Mac, mac),
            Some(PathBuf::from("/Users/ada/Library/Caches/Suit"))
        );
        let windows = with(&[("LOCALAPPDATA", r"C:\Users\ada\AppData\Local")]);
        assert_eq!(
            cache_folder_in(System::Windows, windows),
            Some(
                PathBuf::from(r"C:\Users\ada\AppData\Local")
                    .join("Suit")
                    .join("cache")
            )
        );
    }

    #[test]
    fn a_whole_windows_path_is_written_the_usual_way() {
        let usual = |text: &str| without_the_long_form(PathBuf::from(text));
        assert_eq!(usual(r"\\?\C:\Users\ada"), PathBuf::from(r"C:\Users\ada"));
        assert_eq!(usual(r"C:\Users\ada"), PathBuf::from(r"C:\Users\ada"));
        let elsewhere = r"\\?\UNC\server\share";
        assert_eq!(usual(elsewhere), PathBuf::from(elsewhere));
    }
}

#[cfg(test)]
mod still_tests {
    use super::Clip;

    #[test]
    fn frames_that_draw_the_same_share_a_picture() {
        let clip = Clip {
            frames: vec![vec![0], vec![1], vec![1], vec![1], vec![0]],
            ..Clip::default()
        };
        let firsts: Vec<usize> = (0..6).map(|index| clip.still_since(index)).collect();
        assert_eq!(firsts, [0, 1, 1, 1, 4, 5]);
    }
}
