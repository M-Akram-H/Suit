//! What Suit writes down for itself around an update: when it last asked for one, and,
//! when it closes to be updated, which deck to open again once it has started anew.

use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};

use crate::Version;

/// The note's name, in Suit's own folder.
const NOTE: &str = "updating.json";
/// How long a note is good for. A Suit started much later than the update was is started
/// for something else, and should not be handed an old deck.
const FRESH: Duration = Duration::from_secs(30 * 60);

#[derive(Serialize, Deserialize)]
struct Note {
    /// The deck that was open, if it had a file.
    deck: Option<PathBuf>,
    from: String,
    to: String,
    /// Seconds since 1970.
    at: u64,
}

/// What a Suit that has started after an update is told by the one before it.
#[derive(Debug, PartialEq)]
pub struct Restarted {
    /// The deck to open again.
    pub deck: Option<PathBuf>,
    /// The version that closed to be updated, and the one it was updating to.
    pub from: Version,
    pub to: Version,
}

impl Restarted {
    /// What to tell the person, said by the Suit that has started: whether the update
    /// went through.
    pub fn message(&self) -> String {
        let running = Version::running();
        match running == self.to {
            true => format!("Suit has been updated from {} to {running}.", self.from),
            false => format!(
                "Suit could not be updated to {}: this is still Suit {running}. The download \
                 page has the update, to install by hand.",
                self.to
            ),
        }
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// Notes, in Suit's own folder `own`, that this Suit is closing to be updated to `to`,
/// with `deck` open, for the Suit that starts after it.
pub fn note_restart(own: &Path, deck: Option<&Path>, to: Version) -> Result<(), String> {
    let note = Note {
        deck: deck.map(Path::to_path_buf),
        from: Version::running().to_string(),
        to: to.to_string(),
        at: now(),
    };
    let text = serde_json::to_string_pretty(&note).map_err(|problem| problem.to_string())?;
    fs::create_dir_all(own)
        .and_then(|()| fs::write(own.join(NOTE), text))
        .map_err(|problem| format!("Suit could not note which deck to open again: {problem}"))
}

/// Takes the note an updated Suit left in `own`, if it left one lately. A note is read
/// once: it is gone afterwards.
pub fn take_restart(own: &Path) -> Option<Restarted> {
    let file = own.join(NOTE);
    let text = fs::read_to_string(&file).ok()?;
    let _ = fs::remove_file(&file);
    let note: Note = serde_json::from_str(&text).ok()?;
    if now().saturating_sub(note.at) > FRESH.as_secs() {
        return None;
    }
    Some(Restarted {
        deck: note.deck,
        from: Version::parse(&note.from)?,
        to: Version::parse(&note.to)?,
    })
}

/// When Suit last asked for a newer version, kept in a file so that it asks once a day
/// however often it is started.
pub struct Schedule {
    file: PathBuf,
}

/// How long after asking Suit asks again. A little under a day, so that someone who starts
/// Suit at about the same time each day is asked each day.
const AGAIN: Duration = Duration::from_secs(20 * 60 * 60);

#[derive(Default, Serialize, Deserialize)]
struct Asked {
    /// Seconds since 1970.
    #[serde(default)]
    at: u64,
}

impl Schedule {
    /// Keeps the time in `updates.json` in Suit's own folder `own`.
    pub fn in_folder(own: &Path) -> Schedule {
        Schedule {
            file: own.join("updates.json"),
        }
    }

    fn asked(&self) -> Asked {
        fs::read_to_string(&self.file)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// Whether it is time to ask again.
    pub fn due(&self) -> bool {
        let at = self.asked().at;
        // A clock put back makes the last time lie ahead: that is asked again, too.
        at > now() || now() - at >= AGAIN.as_secs()
    }

    /// Notes that Suit has just asked.
    pub fn asked_now(&self) {
        if let Some(folder) = self.file.parent() {
            let _ = fs::create_dir_all(folder);
        }
        if let Ok(text) = serde_json::to_string(&Asked { at: now() }) {
            let _ = fs::write(&self.file, text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("suit-update-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        folder
    }

    #[test]
    fn the_deck_is_carried_across_once() {
        let own = scratch("note");
        let deck = Path::new("/somewhere/talk.suit.json");
        note_restart(&own, Some(deck), Version(9, 0, 0)).unwrap();
        let restarted = take_restart(&own).unwrap();
        assert_eq!(restarted.deck.as_deref(), Some(deck));
        assert_eq!(restarted.from, Version::running());
        assert_eq!(restarted.to, Version(9, 0, 0));
        assert!(
            restarted
                .message()
                .starts_with("Suit could not be updated to 9.0.0")
        );
        assert_eq!(take_restart(&own), None, "a note is read once");

        // A note left long ago is no longer meant.
        let old = Note {
            deck: None,
            from: "1.0.0".into(),
            to: Version::running().to_string(),
            at: now() - 2 * 60 * 60,
        };
        fs::write(own.join(NOTE), serde_json::to_string(&old).unwrap()).unwrap();
        assert_eq!(take_restart(&own), None);

        note_restart(&own, None, Version::running()).unwrap();
        let restarted = take_restart(&own).unwrap();
        assert!(restarted.message().starts_with("Suit has been updated"));
        let _ = fs::remove_dir_all(&own);
    }

    #[test]
    fn suit_asks_once_a_day() {
        let own = scratch("schedule");
        let schedule = Schedule::in_folder(&own);
        assert!(schedule.due(), "never asked");
        schedule.asked_now();
        assert!(!schedule.due());
        let yesterday = Asked {
            at: now() - 25 * 60 * 60,
        };
        fs::write(&schedule.file, serde_json::to_string(&yesterday).unwrap()).unwrap();
        assert!(schedule.due());
        let _ = fs::remove_dir_all(&own);
    }
}
