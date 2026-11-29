//! Nothing is lost to a crash, a power cut, or a computer turned off with Suit open.
//!
//! Two things make that so. A deck is saved so that its file is at every moment either the
//! old deck or the new one, whole ([`write_safely`]). And while a deck has changes that
//! are not saved, a copy of it is kept in Suit's own folder, rewritten a moment after
//! every change ([`Keeper`]). Each running Suit holds a lock on a file of its own there;
//! a copy whose lock nobody holds belongs to a Suit that ended without closing, and is
//! offered back the next time Suit starts ([`left_behind`]).

use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::mpsc::{self, Sender},
    thread::{self, JoinHandle},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use suit_core::Deck;

use crate::Session;

/// How long after a change the copy is written: changes made in quick succession, like
/// typing, are written once.
const SETTLE: Duration = Duration::from_millis(800);

/// What is kept of a deck with unsaved changes.
#[derive(Serialize, Deserialize)]
struct Kept {
    /// The deck's file, if it has one.
    path: Option<PathBuf>,
    /// When the copy was written, in seconds since 1970.
    written: u64,
    slide: usize,
    step: Option<usize>,
    deck: Deck,
}

/// Writes `bytes` to `path` so that, whatever happens while it is being written, the file
/// holds either what it held before or all of `bytes`: they go to a file of their own next
/// to it, which is put on the disk and then takes the place of the old one.
pub fn write_safely(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let folder = match path.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => folder.to_path_buf(),
        _ => PathBuf::from("."),
    };
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let fresh = folder.join(format!(".{name}.{}.new", std::process::id()));
    let written = (|| {
        let mut file = File::create(&fresh)?;
        file.write_all(bytes)?;
        file.sync_all()
    })();
    if let Err(error) = written.and_then(|()| fs::rename(&fresh, path)) {
        let _ = fs::remove_file(&fresh);
        return Err(error);
    }
    // The new name is on the disk once the folder is: without this, a power cut could
    // leave the folder pointing at the old file.
    #[cfg(unix)]
    if let Ok(folder) = File::open(&folder) {
        let _ = folder.sync_all();
    }
    Ok(())
}

/// Keeps a copy of the open deck while it has unsaved changes. One per running Suit.
pub struct Keeper {
    /// The copy.
    file: PathBuf,
    /// Held for as long as this Suit runs: a copy next to a lock nobody holds was left.
    lock_file: PathBuf,
    lock: Option<File>,
    /// The revision of the deck in the copy, if there is a copy.
    kept: Option<u64>,
    /// The revision that changed last, and when it was first seen.
    pending: Option<(u64, Instant)>,
    writer: Option<Sender<Job>>,
    thread: Option<JoinHandle<()>>,
}

enum Job {
    Write(PathBuf, Vec<u8>),
    Remove(PathBuf),
}

impl Keeper {
    /// Starts keeping copies in `folder`, which is made if need be.
    pub fn start(folder: &Path) -> io::Result<Keeper> {
        fs::create_dir_all(folder)?;
        // A name no other running Suit has: this process's number, and a count for the
        // rare second keeper in one process (tests).
        let pid = std::process::id();
        let (lock_file, lock) = (0..1000)
            .find_map(|count| {
                let path = folder.join(format!("instance-{pid}-{count}.lock"));
                let file = OpenOptions::new()
                    .create(true)
                    .truncate(false)
                    .write(true)
                    .open(&path)
                    .ok()?;
                file.try_lock().ok()?;
                Some((path, file))
            })
            .ok_or_else(|| io::Error::other("no lock could be taken"))?;
        let file = lock_file.with_extension("suit.json");
        // The copy is written on a thread of its own: putting it on the disk can take a
        // moment, which the window is not to wait for.
        let (writer, jobs) = mpsc::channel::<Job>();
        let thread = thread::spawn(move || {
            for job in jobs {
                match job {
                    Job::Write(path, bytes) => {
                        if let Err(error) = write_safely(&path, &bytes) {
                            eprintln!("suit: cannot keep a copy at {}: {error}", path.display());
                        }
                    }
                    Job::Remove(path) => {
                        let _ = fs::remove_file(path);
                    }
                }
            }
        });
        Ok(Keeper {
            file,
            lock_file,
            lock: Some(lock),
            kept: None,
            pending: None,
            writer: Some(writer),
            thread: Some(thread),
        })
    }

    fn send(&self, job: Job) -> bool {
        self.writer
            .as_ref()
            .is_some_and(|writer| writer.send(job).is_ok())
    }

    /// Where the copy is kept.
    pub fn file(&self) -> &Path {
        &self.file
    }

    /// Brings the copy up to date with `session`: writes it a moment after a change, and
    /// takes it away once there is nothing unsaved. Cheap when nothing changed; call it
    /// as often as convenient. Returns how long until it wants to be called again.
    pub fn keep(&mut self, session: &Session) -> Option<Duration> {
        if !session.is_dirty() {
            self.pending = None;
            if self.kept.take().is_some() {
                self.send(Job::Remove(self.file.clone()));
            }
            return None;
        }
        let revision = session.revision();
        if self.kept == Some(revision) {
            return None;
        }
        let since = match self.pending {
            Some((pending, since)) if pending == revision => since,
            _ => {
                self.pending = Some((revision, Instant::now()));
                return Some(SETTLE);
            }
        };
        let waited = since.elapsed();
        if waited < SETTLE {
            return Some(SETTLE - waited);
        }
        self.write(session);
        None
    }

    /// Writes the copy now, whatever the time since the last change.
    pub fn write(&mut self, session: &Session) {
        let kept = Kept {
            path: session.path.clone(),
            written: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |since| since.as_secs()),
            slide: session.slide,
            step: session.step,
            deck: session.deck.clone(),
        };
        if let Ok(bytes) = serde_json::to_vec(&kept)
            && self.send(Job::Write(self.file.clone(), bytes))
        {
            self.kept = Some(session.revision());
            self.pending = None;
        }
    }

    /// Suit is closing as it should, its deck saved or its changes thrown away: the copy
    /// is not needed any more. Waits for a copy being written, so that none comes back
    /// after this.
    pub fn finish(mut self) {
        self.writer = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        // A file that is locked cannot be removed on Windows.
        self.lock = None;
        let _ = fs::remove_file(&self.file);
        let _ = fs::remove_file(&self.lock_file);
    }
}

/// A deck a Suit was editing when it ended without closing.
#[derive(Clone, Debug, PartialEq)]
pub struct LeftBehind {
    /// The copy.
    pub file: PathBuf,
    /// The deck's own file, if it had one.
    pub path: Option<PathBuf>,
    /// When the copy was last written.
    pub written: SystemTime,
    pub slides: usize,
}

impl LeftBehind {
    /// The deck's name, as the window shows it.
    pub fn title(&self) -> String {
        self.path
            .as_ref()
            .and_then(|path| path.file_name())
            .map_or("Untitled".to_owned(), |name| {
                name.to_string_lossy().into_owned()
            })
    }

    /// Opens the deck as it was, with its changes still to be saved.
    pub fn restore(&self) -> Result<Session, String> {
        let kept = read(&self.file)?;
        let mut session = Session::new(kept.deck, kept.path);
        // What is restored has not been saved.
        session.saved_revision = u64::MAX;
        let slides = session.deck.slides.len();
        session.select(kept.slide.min(slides.saturating_sub(1)), None);
        session.select(session.slide, kept.step);
        Ok(session)
    }

    /// Throws the copy away.
    pub fn discard(&self) {
        let _ = fs::remove_file(&self.file);
        let _ = fs::remove_file(self.file.with_extension("").with_extension("lock"));
    }
}

fn read(file: &Path) -> Result<Kept, String> {
    let text = fs::read(file).map_err(|e| format!("cannot read {}: {e}", file.display()))?;
    serde_json::from_slice(&text)
        .map_err(|e| format!("{} cannot be read back: {e}", file.display()))
}

/// The decks Suits left behind in `folder`, newest first: copies whose lock nobody holds.
/// A lock left by a Suit that ended without closing is taken away; one held by a Suit that
/// is running is not touched.
pub fn left_behind(folder: &Path) -> Vec<LeftBehind> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let file = entry.path();
        let name = file
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        if !(name.starts_with("instance-") && name.ends_with(".suit.json")) {
            continue;
        }
        let lock_file = file.with_extension("").with_extension("lock");
        // A Suit that is running holds its lock.
        if let Ok(lock) = OpenOptions::new().write(true).open(&lock_file)
            && lock.try_lock().is_err()
        {
            continue;
        }
        match read(&file) {
            Ok(kept) => found.push(LeftBehind {
                file,
                path: kept.path,
                written: UNIX_EPOCH + Duration::from_secs(kept.written),
                slides: kept.deck.slides.len(),
            }),
            // Half a copy, from a Suit that ended while writing it before copies were
            // written safely: nothing to offer.
            Err(problem) => eprintln!("suit: {problem}"),
        }
    }
    // Locks without a copy, left by Suits that ended with nothing unsaved.
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let lock_file = entry.path();
        let name = lock_file
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        if name.starts_with("instance-")
            && name.ends_with(".lock")
            && !lock_file.with_extension("suit.json").exists()
            && let Ok(lock) = OpenOptions::new().write(true).open(&lock_file)
            && lock.try_lock().is_ok()
        {
            drop(lock);
            let _ = fs::remove_file(&lock_file);
        }
    }
    found.sort_by_key(|deck| std::cmp::Reverse(deck.written));
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("suit-recovery-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        folder
    }

    /// Waits for the writer thread to have done what it was given.
    fn settled(what: impl Fn() -> bool) {
        let started = Instant::now();
        while !what() && started.elapsed() < Duration::from_secs(5) {
            thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn a_deck_is_written_whole_or_not_at_all() {
        let folder = folder("safe");
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join("talk.suit.json");
        fs::write(&path, "old").unwrap();
        write_safely(&path, b"new").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "new");
        let others: Vec<_> = fs::read_dir(&folder).unwrap().flatten().collect();
        assert_eq!(others.len(), 1, "nothing is left next to it");
        // Into a folder that is not there, it fails and leaves nothing.
        assert!(write_safely(&folder.join("missing/talk.suit.json"), b"x").is_err());
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn unsaved_changes_are_kept_and_offered_back_after_a_crash() {
        let folder = folder("kept");
        let mut keeper = Keeper::start(&folder).unwrap();
        let mut session = Session::blank();
        assert_eq!(keeper.keep(&session), None, "nothing unsaved, nothing kept");
        session.add_object("Circle").unwrap();
        // A moment after the change, the copy is written.
        assert!(keeper.keep(&session).is_some());
        thread::sleep(SETTLE);
        assert_eq!(keeper.keep(&session), None);
        settled(|| keeper.file().exists());
        assert!(keeper.file().exists());

        // While this Suit runs, its copy is its own.
        assert_eq!(left_behind(&folder), []);

        // A Suit that ends without closing leaves it: dropping the keeper lets go of the
        // lock as the end of the process would.
        let file = keeper.file().to_path_buf();
        drop(keeper);
        let found = left_behind(&folder);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].file, file);
        assert_eq!(found[0].title(), "Untitled");
        let restored = found[0].restore().unwrap();
        assert_eq!(restored.deck, session.deck);
        assert!(
            restored.is_dirty(),
            "what is restored still has to be saved"
        );
        found[0].discard();
        assert_eq!(left_behind(&folder), []);
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_copy_goes_once_the_deck_is_saved_or_suit_closes() {
        let folder = folder("saved");
        let mut keeper = Keeper::start(&folder).unwrap();
        let mut session = Session::blank();
        session.add_object("Square").unwrap();
        keeper.write(&session);
        settled(|| keeper.file().exists());
        assert!(keeper.file().exists());
        session
            .save_as(&folder.join("talk.suit.json"))
            .expect("saved");
        assert_eq!(keeper.keep(&session), None);
        settled(|| !keeper.file().exists());
        assert!(!keeper.file().exists(), "saved: no copy is needed");

        session.add_object("Circle").unwrap();
        keeper.write(&session);
        let (file, lock) = (keeper.file().to_path_buf(), keeper.lock_file.clone());
        keeper.finish();
        assert!(
            !file.exists() && !lock.exists(),
            "closed as it should: nothing left"
        );
        assert_eq!(left_behind(&folder), []);
        let _ = fs::remove_dir_all(&folder);
    }
}
