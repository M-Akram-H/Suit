//! An AppImage is one file, run from wherever it was saved, that installs nothing. So that
//! it can be found in the applications menu as installed programs are, and deck files
//! open in it with a double click, Suit started from an AppImage adds itself to the
//! person's menu: an entry that starts that file, Suit's icon, and what a deck file is.
//!
//! It does so once for each place an AppImage is started from: the first time, and again
//! when the file has been moved or a newer one saved elsewhere, but not when the person
//! took the entry out of the menu themselves. The entry names the file as the program to
//! try first, so desktops leave it out once the file is gone.

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    thread,
};

const ENTRY: &str = include_str!("../../../packaging/linux/suit.desktop");
const KIND: &str = include_str!("../../../packaging/linux/suit.xml");
const ICON: &[u8] = include_bytes!("../../../crates/ui/assets/icon.png");
/// The entry's name: another than the one a distribution's package of Suit puts in the
/// menu, so that each can be there without hiding the other.
const NAME: &str = "suit-appimage.desktop";

/// Adds Suit to the menu if it runs from an AppImage that has not been added from where
/// it is. `own` is Suit's own folder, where it notes which file it added.
pub fn add_to_menu(own: &Path) {
    let Some(appimage) = env::var_os("APPIMAGE").map(PathBuf::from) else {
        return;
    };
    let Some(shared) = shared_folder() else {
        return;
    };
    if !appimage.is_absolute() || !appimage.is_file() {
        return;
    }
    let note = own.join("appimage.txt");
    let named = appimage.to_string_lossy().into_owned();
    if fs::read_to_string(&note).is_ok_and(|added| added.trim() == named) {
        return;
    }
    let applications = shared.join("applications");
    let mime = shared.join("mime");
    let written = [
        (applications.join(NAME), entry(&named).into_bytes()),
        (
            shared.join("icons/hicolor/256x256/apps/suit.png"),
            ICON.to_vec(),
        ),
        (mime.join("packages/suit.xml"), KIND.as_bytes().to_vec()),
    ]
    .into_iter()
    .all(|(file, bytes)| {
        file.parent()
            .is_some_and(|folder| fs::create_dir_all(folder).is_ok())
            && fs::write(file, bytes).is_ok()
    });
    if !written {
        return;
    }
    let _ = fs::create_dir_all(own).and_then(|()| fs::write(&note, &named));
    // The desktop reads the kinds of files, and which programs open them, from caches
    // that these remake. Neither is needed for the entry to show; both are tried.
    thread::spawn(move || {
        let _ = Command::new("update-mime-database").arg(&mime).status();
        let _ = Command::new("update-desktop-database")
            .arg(&applications)
            .status();
    });
}

/// `~/.local/share`, or where `XDG_DATA_HOME` says.
fn shared_folder() -> Option<PathBuf> {
    env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|folder| folder.is_absolute())
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
}

/// The menu entry of Suit's packages, starting the AppImage `file` instead.
fn entry(file: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    for line in ENTRY.lines() {
        if line.starts_with("Exec=") {
            lines.push(format!("Exec={} %f", quoted(file)));
            lines.push(format!("TryExec={}", escaped(file)));
        } else {
            lines.push(line.to_owned());
        }
    }
    lines.push(format!("X-AppImage-Version={}", env!("CARGO_PKG_VERSION")));
    lines.join("\n") + "\n"
}

/// A desktop entry's string, with its backslashes doubled.
fn escaped(text: &str) -> String {
    text.replace('\\', "\\\\")
}

/// A path as one argument of `Exec`: in double quotes, in which `"`, `` ` ``, `$` and `\`
/// are preceded by a backslash, then written as a string (which doubles every backslash),
/// and with `%` doubled, as the desktop entry specification has it.
fn quoted(path: &str) -> String {
    let mut inside = String::new();
    for c in path.chars() {
        if matches!(c, '"' | '`' | '$' | '\\') {
            inside.push('\\');
        }
        inside.push(c);
    }
    escaped(&format!("\"{inside}\"")).replace('%', "%%")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_entry_starts_the_appimage_wherever_it_is() {
        let text = entry("/home/ada/My Apps/Suit-1.0.0-x86_64.AppImage");
        assert!(text.contains("\nExec=\"/home/ada/My Apps/Suit-1.0.0-x86_64.AppImage\" %f\n"));
        assert!(text.contains("\nTryExec=/home/ada/My Apps/Suit-1.0.0-x86_64.AppImage\n"));
        assert!(text.contains("\nMimeType=application/x-suit-deck;\n"));
        assert!(!text.contains("Exec=suit"));
    }

    #[test]
    fn what_a_shell_would_read_in_a_name_is_kept_as_it_is() {
        assert_eq!(quoted("/a/$b \"c\" 100%"), r#""/a/\\$b \\"c\\" 100%%""#);
        assert_eq!(quoted(r"/a\b"), r#""/a\\\\b""#);
    }
}
