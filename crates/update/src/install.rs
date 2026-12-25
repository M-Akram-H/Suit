//! How this Suit was installed, which file of a release updates it, and how that file is
//! installed. Each way ends with a Suit that starts again by itself:
//!
//! - **Windows**: Suit's setup program runs with `/S /RESTART`. It waits until Suit has
//!   closed, updates it where it is with the choices made the first time, and starts it.
//! - **Mac**: the disk image is opened and the new Suit.app copied out next to the old
//!   one while Suit still runs. Once Suit has closed, a small script swaps the two and
//!   opens the new one.
//! - **AppImage**: the new file is put next to the old one and started; the old file goes.
//! - **A Linux package** (Fedora, Red Hat Enterprise Linux, Ubuntu and Debian, Arch and
//!   Omarchy): the distribution's package manager installs the new one, with the person's
//!   password (`pkexec`), and the new Suit is started.
//!
//! Anything else, a Suit built from its source or run with Docker, is updated by hand.

use std::{
    env,
    ffi::OsString,
    fs, io,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use crate::{File, Release, Version};

/// A variable Suit sets for itself when it tries another way of drawing its window. A
/// Suit started anew starts with none.
const TRIES: &str = "SUIT_DRAWING_TRIES";

/// How the Suit that runs was installed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Install {
    /// By Suit's setup program on Windows, into `folder`.
    Windows { folder: PathBuf },
    /// As Suit.app on a Mac; `app` is the app.
    Mac { app: PathBuf },
    /// As one AppImage file, run from where it was saved.
    AppImage { file: PathBuf },
    /// With Suit's package for Fedora.
    Fedora,
    /// With Suit's package for Red Hat Enterprise Linux, or a system made from it.
    RedHat,
    /// With Suit's package for Ubuntu and Debian.
    Debian,
    /// With Suit's package for Arch Linux and Omarchy.
    Arch,
    /// Some other way: built from the source, or run with Docker.
    ByHand,
}

/// The kind of system, for working out how Suit was installed on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum System {
    Windows,
    Mac,
    Linux,
    Other,
}

impl System {
    const HERE: System = if cfg!(windows) {
        System::Windows
    } else if cfg!(target_os = "macos") {
        System::Mac
    } else if cfg!(target_os = "linux") {
        System::Linux
    } else {
        System::Other
    };
}

impl Install {
    /// How the running Suit was installed.
    pub fn here() -> Install {
        let exe = env::current_exe()
            .ok()
            .map(|exe| exe.canonicalize().unwrap_or(exe));
        let appimage = env::var_os("APPIMAGE").map(PathBuf::from);
        Install::detect(exe.as_deref(), appimage.as_deref(), System::HERE, &|path| {
            path.exists()
        })
    }

    /// Works it out from the program `exe`, the AppImage it came from if it did, and what
    /// `exists` on the system.
    fn detect(
        exe: Option<&Path>,
        appimage: Option<&Path>,
        system: System,
        exists: &dyn Fn(&Path) -> bool,
    ) -> Install {
        if system == System::Linux
            && let Some(file) = appimage.filter(|file| file.is_absolute() && exists(file))
        {
            return Install::AppImage {
                file: file.to_path_buf(),
            };
        }
        let Some(exe) = exe else {
            return Install::ByHand;
        };
        let named = |path: Option<&Path>, name: &str| {
            path.and_then(Path::file_name)
                .is_some_and(|given| given == name)
        };
        match system {
            // The setup program leaves its uninstaller next to Suit.
            System::Windows => match exe.parent() {
                Some(folder) if exists(&folder.join("uninstall.exe")) => Install::Windows {
                    folder: folder.to_path_buf(),
                },
                _ => Install::ByHand,
            },
            // Suit.app/Contents/MacOS/suit
            System::Mac => {
                let macos = exe.parent();
                let contents = macos.and_then(Path::parent);
                let app = contents.and_then(Path::parent);
                match app {
                    Some(app)
                        if named(macos, "MacOS")
                            && named(contents, "Contents")
                            && app.extension().is_some_and(|ending| ending == "app") =>
                    {
                        Install::Mac {
                            app: app.to_path_buf(),
                        }
                    }
                    _ => Install::ByHand,
                }
            }
            // A package puts the program in /usr/bin and Suit's Python under a lib
            // folder; which package it was, the system says.
            System::Linux
                if exe == Path::new("/usr/bin/suit")
                    && (exists(Path::new("/usr/lib64/suit"))
                        || exists(Path::new("/usr/lib/suit"))) =>
            {
                let release = |file: &str| exists(Path::new(file));
                // Fedora has a redhat-release too, so it is asked about first.
                if release("/etc/fedora-release") {
                    Install::Fedora
                } else if release("/etc/redhat-release") {
                    Install::RedHat
                } else if release("/etc/debian_version") {
                    Install::Debian
                } else if release("/etc/arch-release") {
                    Install::Arch
                } else {
                    Install::ByHand
                }
            }
            _ => Install::ByHand,
        }
    }

    /// The file of `release` that updates this Suit, if it has one.
    pub fn file<'r>(&self, release: &'r Release) -> Option<&'r File> {
        let arch = env::consts::ARCH;
        let ends = |ending: &str| {
            release
                .files
                .iter()
                .find(|file| file.name.starts_with("Suit-") && file.name.ends_with(ending))
        };
        match self {
            Install::Windows { .. } => ends("-Setup.exe"),
            // Apple calls the processors of its own that Rust calls aarch64 arm64.
            Install::Mac { .. } => ends(match arch {
                "aarch64" => "-arm64.dmg",
                _ => "-x86_64.dmg",
            }),
            Install::AppImage { .. } => ends(&format!("-{arch}.AppImage")),
            Install::Fedora => pick_rpm(release, arch, system_version().as_deref()),
            Install::RedHat => pick_el_rpm(release, arch, system_version().as_deref()),
            Install::Debian => {
                // Debian's names for the processors.
                let arch = match arch {
                    "x86_64" => "amd64",
                    "aarch64" => "arm64",
                    other => other,
                };
                package(release, "suit_", &format!("_{arch}.deb"))
            }
            Install::Arch => package(release, "suit-", &format!("-{arch}.pkg.tar.zst")),
            Install::ByHand => None,
        }
    }

    /// The package manager that installs this Suit's updates, and the command that does,
    /// to be followed by the package.
    fn package_manager(&self) -> Option<(&'static str, &'static [&'static str])> {
        match self {
            Install::Fedora | Install::RedHat => Some(("dnf", &["/usr/bin/dnf", "install", "-y"])),
            Install::Debian => Some(("apt", &["/usr/bin/apt-get", "install", "-y"])),
            Install::Arch => Some(("pacman", &["/usr/bin/pacman", "-U", "--noconfirm"])),
            _ => None,
        }
    }

    /// Why this Suit cannot install an update itself, if it cannot. The person can still
    /// download it from the release's page.
    pub fn why_not(&self) -> Option<String> {
        match self {
            Install::Windows { .. } => None,
            Install::Mac { app } => {
                let text = app.to_string_lossy();
                // macOS runs an app it has not seen moved from where it was downloaded
                // from a read-only copy of its own.
                if text.contains("/AppTranslocation/") {
                    return Some(
                        "Suit runs from where it was downloaded rather than from \
                         Applications, so it cannot replace itself. Drag it to \
                         Applications first."
                            .to_owned(),
                    );
                }
                let folder = app.parent()?;
                (!writable(folder)).then(|| cannot_write(folder))
            }
            Install::AppImage { file } => {
                let folder = file.parent()?;
                (!writable(folder)).then(|| cannot_write(folder))
            }
            Install::Fedora | Install::RedHat | Install::Debian | Install::Arch => {
                (!Path::new("/usr/bin/pkexec").exists()).then(|| {
                    let by = self.package_manager().map_or("", |(name, _)| name);
                    format!(
                        "Installing a package needs pkexec, to ask for the password, and \
                         this system has none. Install the update with {by} by hand."
                    )
                })
            }
            Install::ByHand => Some(
                "This Suit was not installed with one of Suit's installers (it was built \
                 from its source, or runs with Docker), so it cannot install an update \
                 itself."
                    .to_owned(),
            ),
        }
    }

    /// The folder to download the update to, there and ready: for an AppImage the one it is
    /// in, as the new file goes there; otherwise one of Suit's own, made anew, so that what
    /// an update before left in it is gone.
    pub fn download_folder(&self) -> Result<PathBuf, String> {
        if let Install::AppImage { file } = self {
            let folder = file.parent().ok_or("The AppImage is in no folder.")?;
            return Ok(folder.to_path_buf());
        }
        let folder = own_folder(cfg!(target_os = "linux"), |variable| env::var_os(variable));
        make_anew(&folder)
            .map_err(|problem| format!("{} could not be made: {problem}", folder.display()))?;
        Ok(folder)
    }

    /// Installs `downloaded`, the file that updates this Suit to `to`. Once this has
    /// succeeded Suit is to close straight away: what finishes the update, and starts Suit
    /// again, is waiting for that, or has started already.
    pub fn install(&self, downloaded: &Path, to: Version) -> Result<(), String> {
        match self {
            Install::Windows { .. } => {
                Command::new(downloaded)
                    .args(["/S", "/RESTART"])
                    .env_remove(TRIES)
                    .spawn()
                    .map_err(|problem| format!("The setup program did not start: {problem}"))?;
                Ok(())
            }
            Install::Mac { app } => mac(app, downloaded),
            Install::AppImage { file } => appimage(file, downloaded, to),
            Install::Fedora | Install::RedHat | Install::Debian | Install::Arch => {
                let (name, command) = self.package_manager().ok_or("No package manager.")?;
                with_package_manager(name, command, downloaded)
            }
            Install::ByHand => Err(self.why_not().unwrap_or_default()),
        }
    }
}

/// Suit's own folder for updates. On Windows and a Mac the folder for passing files is each
/// person's own. On Linux everyone on the computer shares it, and the package that is
/// downloaded is installed as root: there it goes into the person's cache.
fn own_folder(linux: bool, set: impl Fn(&str) -> Option<OsString>) -> PathBuf {
    let under = |variable: &str| {
        set(variable)
            .map(PathBuf::from)
            .filter(|folder| folder.is_absolute())
    };
    linux
        .then(|| under("XDG_CACHE_HOME").or_else(|| Some(under("HOME")?.join(".cache"))))
        .flatten()
        .map_or_else(
            || env::temp_dir().join("suit-update"),
            |cache| cache.join("suit").join("update"),
        )
}

/// Makes `folder` anew and empty, for this person alone. One that is there and cannot be
/// removed is somebody else's, who could change what is downloaded into it before it is
/// installed: that is refused.
fn make_anew(folder: &Path) -> io::Result<()> {
    match fs::remove_dir_all(folder) {
        Err(problem) if problem.kind() != io::ErrorKind::NotFound => return Err(problem),
        _ => {}
    }
    if let Some(parent) = folder.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut new = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        new.mode(0o700);
    }
    // Not `recursive`, which would take a folder that somebody has just put there.
    new.create(folder)
}

/// Of a release's packages for Fedora, the one for `fedora` (as `/etc/os-release` gives
/// its version) if there is one, or else the one for the latest Fedora.
fn pick_rpm<'r>(release: &'r Release, arch: &str, fedora: Option<&str>) -> Option<&'r File> {
    let ending = format!(".{arch}.rpm");
    let mut packages: Vec<&File> = release
        .files
        .iter()
        .filter(|file| file.name.starts_with("suit-") && file.name.ends_with(&ending))
        .filter(|file| file.name.contains(".fc"))
        .collect();
    let made_for = |file: &File| -> u32 {
        let name = file.name.trim_end_matches(&ending);
        let at = name.rfind(".fc").map_or(name.len(), |at| at + 3);
        name[at..].parse().unwrap_or(0)
    };
    packages.sort_by_key(|file| made_for(file));
    let wanted: Option<u32> = fedora.and_then(|version| version.parse().ok());
    packages
        .iter()
        .find(|file| Some(made_for(file)) == wanted)
        .or(packages.last())
        .copied()
}

/// Of a release's files, the first whose name starts and ends like this.
fn package<'r>(release: &'r Release, start: &str, ending: &str) -> Option<&'r File> {
    release
        .files
        .iter()
        .find(|file| file.name.starts_with(start) && file.name.ends_with(ending))
}

/// Of a release's packages for Red Hat Enterprise Linux, the one for the version that
/// runs (`9.6` takes `.el9`). One made for another version would not install.
fn pick_el_rpm<'r>(release: &'r Release, arch: &str, version: Option<&str>) -> Option<&'r File> {
    let major = version?.split('.').next()?;
    package(release, "suit-", &format!(".el{major}.{arch}.rpm"))
}

/// The version of the system that runs, from `/etc/os-release`.
fn system_version() -> Option<String> {
    let release = fs::read_to_string("/etc/os-release").ok()?;
    release.lines().find_map(|line| {
        line.strip_prefix("VERSION_ID=")
            .map(|value| value.trim_matches('"').to_owned())
    })
}

/// Whether the person may write into `folder`, found by trying.
fn writable(folder: &Path) -> bool {
    let probe = folder.join(format!(".suit-update-{}", std::process::id()));
    let written = fs::write(&probe, b"").is_ok();
    let _ = fs::remove_file(&probe);
    written
}

fn cannot_write(folder: &Path) -> String {
    format!(
        "Your account may not change {}, where Suit is, so Suit cannot replace itself.",
        folder.display()
    )
}

/// Starts `program` on its own, so that it goes on when Suit closes.
fn start_apart(command: &mut Command) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    command
        .env_remove(TRIES)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(drop)
}

/// The command `program` with `args`, run to its end; what it said if it failed.
fn run(program: &str, args: &[&std::ffi::OsStr]) -> Result<(), String> {
    let output = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|problem| format!("{program} did not start: {problem}"))?;
    match output.status.success() {
        true => Ok(()),
        false => {
            let said = String::from_utf8_lossy(&output.stderr);
            let last = said.lines().rev().find(|line| !line.trim().is_empty());
            Err(format!(
                "{program} did not succeed{}",
                last.map_or(String::new(), |line| format!(": {}", line.trim()))
            ))
        }
    }
}

/// What finishes an update on a Mac once Suit has closed: waits for Suit to end (for two
/// minutes at most), puts the new Suit.app in the old one's place, and opens it. Should
/// the new one not go in, the old one is put back.
const MAC_FINISH: &str = r#"#!/bin/sh
pid="$1" app="$2" staged="$3" dmg="$4"
tries=0
while kill -0 "$pid" 2>/dev/null; do
    sleep 0.5
    tries=$((tries + 1))
    [ "$tries" -gt 240 ] && exit 1
done
old="$(dirname "$app")/.Suit-old.app"
rm -rf "$old"
if mv "$app" "$old"; then
    if mv "$staged" "$app"; then
        rm -rf "$old"
    else
        mv "$old" "$app"
    fi
fi
rm -rf "$staged"
rm -f "$dmg" "$0"
xattr -dr com.apple.quarantine "$app" 2>/dev/null
open "$app"
"#;

/// Opens the disk image `dmg`, agreeing to its licence as the person did when they first
/// installed Suit, copies the new Suit.app next to `app`, and leaves the rest to
/// [`MAC_FINISH`].
fn mac(app: &Path, dmg: &Path) -> Result<(), String> {
    let folder = app.parent().ok_or("Suit.app is in no folder.")?;
    let staged = folder.join(".Suit-update.app");
    if staged.exists() {
        fs::remove_dir_all(&staged)
            .map_err(|problem| format!("{} could not be cleared: {problem}", staged.display()))?;
    }
    let mount = env::temp_dir().join(format!("suit-update-{}", std::process::id()));
    fs::create_dir_all(&mount).map_err(|problem| problem.to_string())?;
    // hdiutil shows the licence and asks; `yes` agrees, and is stopped once hdiutil is done.
    let attach = "{ yes || true; } | PAGER=cat hdiutil attach -nobrowse -noautoopen -readonly \
                  -mountpoint \"$1\" \"$2\" >/dev/null";
    let opened = run(
        "/bin/sh",
        &[
            "-c".as_ref(),
            attach.as_ref(),
            "sh".as_ref(),
            mount.as_os_str(),
            dmg.as_os_str(),
        ],
    );
    let copied = opened.and_then(|()| {
        let new = mount.join("Suit.app");
        match new.is_dir() {
            true => run("/usr/bin/ditto", &[new.as_os_str(), staged.as_os_str()]),
            false => Err("The disk image holds no Suit.app.".to_owned()),
        }
    });
    let _ = run(
        "/usr/bin/hdiutil",
        &["detach".as_ref(), "-quiet".as_ref(), mount.as_os_str()],
    )
    .or_else(|_| {
        run(
            "/usr/bin/hdiutil",
            &["detach".as_ref(), "-force".as_ref(), mount.as_os_str()],
        )
    });
    let _ = fs::remove_dir(&mount);
    if let Err(problem) = copied {
        let _ = fs::remove_dir_all(&staged);
        return Err(problem);
    }
    let script = env::temp_dir().join(format!("suit-update-{}.sh", std::process::id()));
    fs::write(&script, MAC_FINISH).map_err(|problem| problem.to_string())?;
    start_apart(
        Command::new("/bin/sh")
            .arg(&script)
            .arg(std::process::id().to_string())
            .arg(app)
            .arg(&staged)
            .arg(dmg),
    )
    .map_err(|problem| format!("The update could not be finished: {problem}"))
}

/// Where the new AppImage goes: under the old one's name with the new version in it, if
/// the old name has the version in it, as Suit's AppImages are named; else in the old
/// one's place, under the name the person gave it.
fn appimage_target(old: &Path, to: Version) -> PathBuf {
    let running = Version::running().to_string();
    let name = old.file_name().unwrap_or_default().to_string_lossy();
    match name.contains(&running) {
        true => old.with_file_name(name.replace(&running, &to.to_string())),
        false => old.to_path_buf(),
    }
}

/// Puts the downloaded AppImage in place, starts it, and lets the old one go.
fn appimage(old: &Path, downloaded: &Path, to: Version) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(downloaded, fs::Permissions::from_mode(0o755)).map_err(|problem| {
            format!("The new AppImage could not be made a program: {problem}")
        })?;
    }
    let target = appimage_target(old, to);
    if target != downloaded {
        fs::rename(downloaded, &target)
            .map_err(|problem| format!("The new AppImage could not be put in place: {problem}"))?;
    }
    start_apart(&mut Command::new(&target))
        .map_err(|problem| format!("The new AppImage did not start: {problem}"))?;
    // The running Suit keeps what it has open of the old file; the file itself can go.
    if target != old {
        let _ = fs::remove_file(old);
    }
    Ok(())
}

/// Has the package manager `name` install the downloaded package with `command`, asking
/// for the password through `pkexec`, and starts the new Suit.
fn with_package_manager(name: &str, command: &[&str], file: &Path) -> Result<(), String> {
    let output = Command::new("/usr/bin/pkexec")
        .args(command)
        .arg(file)
        .stdin(Stdio::null())
        .output()
        .map_err(|problem| format!("pkexec did not start: {problem}"))?;
    let _ = fs::remove_file(file);
    match output.status.code() {
        Some(0) => {}
        // pkexec's way of saying that the password was not given.
        Some(126 | 127) => {
            return Err("The update was not installed: the password was not given.".to_owned());
        }
        _ => {
            let said = String::from_utf8_lossy(&output.stderr);
            let last = said.lines().rev().find(|line| !line.trim().is_empty());
            return Err(format!(
                "{name} could not install the update{}",
                last.map_or(String::new(), |line| format!(": {}", line.trim()))
            ));
        }
    }
    start_apart(&mut Command::new("/usr/bin/suit"))
        .map_err(|problem| format!("Suit was updated, but did not start again: {problem}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn there<'a>(paths: &'a [&'a str]) -> impl Fn(&Path) -> bool + 'a {
        move |path| paths.iter().any(|given| Path::new(given) == path)
    }

    #[test]
    fn how_suit_was_installed_is_worked_out() {
        // Written with / so that the test reads them the same on every system.
        let windows = Path::new("C:/Users/ana/AppData/Local/Programs/Suit/suit.exe");
        let uninstaller = "C:/Users/ana/AppData/Local/Programs/Suit/uninstall.exe";
        assert!(matches!(
            Install::detect(Some(windows), None, System::Windows, &there(&[uninstaller])),
            Install::Windows { .. }
        ));
        // Built from the source, there is no uninstaller.
        assert_eq!(
            Install::detect(Some(windows), None, System::Windows, &there(&[])),
            Install::ByHand
        );

        let mac = Path::new("/Applications/Suit.app/Contents/MacOS/suit");
        assert_eq!(
            Install::detect(Some(mac), None, System::Mac, &there(&[])),
            Install::Mac {
                app: PathBuf::from("/Applications/Suit.app")
            }
        );
        let built = Path::new("/Users/ana/Suit/target/release/suit");
        assert_eq!(
            Install::detect(Some(built), None, System::Mac, &there(&[])),
            Install::ByHand
        );

        let image = Path::new("/home/ana/Applications/Suit-1.0.1-x86_64.AppImage");
        let inside = Path::new("/tmp/.mount_SuitXYZ/usr/bin/suit");
        let file = "/home/ana/Applications/Suit-1.0.1-x86_64.AppImage";
        assert_eq!(
            Install::detect(Some(inside), Some(image), System::Linux, &there(&[file])),
            Install::AppImage {
                file: image.to_path_buf()
            }
        );
        let fedora = ["/etc/fedora-release", "/usr/lib64/suit"];
        assert_eq!(
            Install::detect(
                Some(Path::new("/usr/bin/suit")),
                None,
                System::Linux,
                &there(&fedora)
            ),
            Install::Fedora
        );
        // Each system's package is told apart by what the system says it is.
        for (says, install) in [
            (&["/etc/redhat-release"][..], Install::RedHat),
            (
                &["/etc/fedora-release", "/etc/redhat-release"],
                Install::Fedora,
            ),
            (&["/etc/debian_version"], Install::Debian),
            (&["/etc/arch-release"], Install::Arch),
        ] {
            let mut paths = says.to_vec();
            paths.push("/usr/lib/suit");
            let found = Install::detect(
                Some(Path::new("/usr/bin/suit")),
                None,
                System::Linux,
                &there(&paths),
            );
            assert_eq!(found, install);
        }
        // The same program somewhere else, or without a package of Suit's, is updated by
        // hand.
        assert_eq!(
            Install::detect(
                Some(Path::new("/usr/local/bin/suit")),
                None,
                System::Linux,
                &there(&fedora)
            ),
            Install::ByHand
        );
        assert_eq!(
            Install::detect(
                Some(Path::new("/usr/bin/suit")),
                None,
                System::Linux,
                &there(&["/usr/lib64/suit"])
            ),
            Install::ByHand
        );
        assert_eq!(
            Install::detect(None, None, System::Linux, &there(&[])),
            Install::ByHand
        );
    }

    fn release(names: &[&str]) -> Release {
        Release {
            version: Version(1, 2, 0),
            page: String::new(),
            notes: String::new(),
            files: names
                .iter()
                .map(|name| File {
                    name: (*name).to_owned(),
                    url: String::new(),
                    size: 1,
                    sha256: None,
                })
                .collect(),
        }
    }

    #[test]
    fn each_install_finds_its_file() {
        let all = release(&[
            "suit-1.2.0-1.fc43.x86_64.rpm",
            "suit-1.2.0-1.fc44.x86_64.rpm",
            "Suit-1.2.0-arm64.dmg",
            "Suit-1.2.0-Setup.exe",
            "Suit-1.2.0-x86_64.AppImage",
            "suit-slides.zip",
        ]);
        let name = |install: Install| install.file(&all).map(|file| file.name.as_str());
        let windows = Install::Windows {
            folder: PathBuf::new(),
        };
        assert_eq!(name(windows), Some("Suit-1.2.0-Setup.exe"));
        assert_eq!(name(Install::ByHand), None);
        if env::consts::ARCH == "x86_64" {
            let appimage = Install::AppImage {
                file: PathBuf::new(),
            };
            assert_eq!(name(appimage), Some("Suit-1.2.0-x86_64.AppImage"));
        }
        let rpm = |fedora| pick_rpm(&all, "x86_64", fedora).map(|file| file.name.as_str());
        assert_eq!(rpm(Some("43")), Some("suit-1.2.0-1.fc43.x86_64.rpm"));
        assert_eq!(rpm(Some("44")), Some("suit-1.2.0-1.fc44.x86_64.rpm"));
        // A Fedora there is no package for yet takes the one for the latest.
        assert_eq!(rpm(Some("45")), Some("suit-1.2.0-1.fc44.x86_64.rpm"));
        assert_eq!(rpm(None), Some("suit-1.2.0-1.fc44.x86_64.rpm"));
        assert_eq!(pick_rpm(&all, "aarch64", Some("44")), None);
        assert_eq!(
            Install::Fedora.file(&release(&["Suit-1.2.0-Setup.exe"])),
            None
        );
    }

    #[test]
    fn each_distribution_takes_only_its_own_package() {
        let all = release(&[
            "suit-1.2.0-1.el9.x86_64.rpm",
            "suit-1.2.0-1.el10.x86_64.rpm",
            "suit-1.2.0-1.fc44.x86_64.rpm",
            "suit_1.2.0-1_amd64.deb",
            "suit-1.2.0-1-x86_64.pkg.tar.zst",
        ]);
        let el = |version| pick_el_rpm(&all, "x86_64", version).map(|file| file.name.as_str());
        assert_eq!(el(Some("9.6")), Some("suit-1.2.0-1.el9.x86_64.rpm"));
        assert_eq!(el(Some("10")), Some("suit-1.2.0-1.el10.x86_64.rpm"));
        assert_eq!(el(Some("8.10")), None);
        // Fedora does not take Red Hat's, even when it knows of no other.
        let red_hat = release(&["suit-1.2.0-1.el9.x86_64.rpm"]);
        assert_eq!(pick_rpm(&red_hat, "x86_64", Some("44")), None);
        if env::consts::ARCH == "x86_64" {
            let name = |install: Install| install.file(&all).map(|file| file.name.as_str());
            assert_eq!(name(Install::Debian), Some("suit_1.2.0-1_amd64.deb"));
            assert_eq!(name(Install::Arch), Some("suit-1.2.0-1-x86_64.pkg.tar.zst"));
        }
    }

    #[test]
    fn a_new_appimage_takes_the_old_ones_name() {
        let running = Version::running();
        let to = Version(running.0 + 1, 0, 0);
        let old = PathBuf::from(format!("/home/ana/Apps/Suit-{running}-x86_64.AppImage"));
        assert_eq!(
            appimage_target(&old, to),
            PathBuf::from(format!("/home/ana/Apps/Suit-{to}-x86_64.AppImage"))
        );
        // A name the person chose is kept.
        let chosen = PathBuf::from("/home/ana/bin/suit");
        assert_eq!(appimage_target(&chosen, to), chosen);
    }

    /// The script that finishes an update on a Mac, run here with stand-ins for macOS's
    /// `open` and `xattr`: it waits for Suit to end, swaps the apps, and opens the new one.
    #[cfg(unix)]
    #[test]
    fn the_mac_script_swaps_the_apps_once_suit_has_closed() {
        use std::{os::unix::fs::PermissionsExt, time::Duration};
        let folder = env::temp_dir().join(format!("suit-mac-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let (apps, stand_ins) = (folder.join("Applications"), folder.join("bin"));
        let app = apps.join("Suit.app");
        let staged = apps.join(".Suit-update.app");
        fs::create_dir_all(app.join("Contents")).unwrap();
        fs::create_dir_all(staged.join("Contents")).unwrap();
        fs::write(app.join("Contents/version"), "old").unwrap();
        fs::write(staged.join("Contents/version"), "new").unwrap();
        let dmg = folder.join("Suit.dmg");
        fs::write(&dmg, "").unwrap();
        let opened = folder.join("opened");
        fs::create_dir_all(&stand_ins).unwrap();
        for (name, body) in [
            ("open", format!("echo \"$1\" > '{}'", opened.display())),
            ("xattr", String::new()),
        ] {
            let file = stand_ins.join(name);
            fs::write(&file, format!("#!/bin/sh\n{body}\n")).unwrap();
            fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let script = folder.join("finish.sh");
        fs::write(&script, MAC_FINISH).unwrap();

        // Suit, still running for a moment.
        let mut suit = Command::new("sleep").arg("1").spawn().unwrap();
        let path = format!(
            "{}:{}",
            stand_ins.display(),
            env::var("PATH").unwrap_or_default()
        );
        let mut finish = Command::new("/bin/sh")
            .arg(&script)
            .arg(suit.id().to_string())
            .args([&app, &staged, &dmg])
            .env("PATH", path)
            .spawn()
            .unwrap();
        std::thread::sleep(Duration::from_millis(400));
        assert_eq!(
            fs::read_to_string(app.join("Contents/version")).unwrap(),
            "old",
            "nothing is touched while Suit runs"
        );
        suit.wait().unwrap();
        assert!(finish.wait().unwrap().success());
        assert_eq!(
            fs::read_to_string(app.join("Contents/version")).unwrap(),
            "new"
        );
        assert!(!staged.exists() && !dmg.exists() && !script.exists());
        assert!(!apps.join(".Suit-old.app").exists(), "the old app is gone");
        assert_eq!(
            fs::read_to_string(&opened).unwrap().trim(),
            app.to_string_lossy()
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_package_is_not_downloaded_where_others_can_reach_it() {
        let home = env::temp_dir().join("home");
        let cache = env::temp_dir().join("cache");
        let set = |cache: Option<&Path>| {
            let (home, cache) = (home.clone(), cache.map(Path::to_path_buf));
            move |variable: &str| match variable {
                "HOME" => Some(home.clone().into_os_string()),
                "XDG_CACHE_HOME" => cache.clone().map(PathBuf::into_os_string),
                _ => None,
            }
        };
        assert_eq!(own_folder(true, set(None)), home.join(".cache/suit/update"));
        assert_eq!(
            own_folder(true, set(Some(&cache))),
            cache.join("suit/update")
        );
        assert_eq!(
            own_folder(true, set(Some(Path::new("somewhere")))),
            home.join(".cache/suit/update"),
            "a folder that depends on where Suit was started is no place"
        );
        let shared = env::temp_dir().join("suit-update");
        assert_eq!(own_folder(false, set(None)), shared);
        assert_eq!(own_folder(true, |_| None), shared, "made anew all the same");
    }

    #[cfg(unix)]
    #[test]
    fn the_folder_for_updates_is_made_anew_for_one_person() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let base = env::temp_dir().join(format!("suit-folder-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let folder = base.join("cache/suit/update");
        let is_private = || {
            let mode = fs::symlink_metadata(&folder).unwrap().permissions().mode();
            let empty = fs::read_dir(&folder).unwrap().next().is_none();
            mode & 0o777 == 0o700 && empty
        };
        make_anew(&folder).unwrap();
        assert!(is_private(), "one that was not there");

        fs::write(folder.join("left.rpm"), "from before").unwrap();
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o777)).unwrap();
        make_anew(&folder).unwrap();
        assert!(is_private(), "one that anybody could write into");

        // A link put in its place is not followed: what it leads to is left alone.
        let elsewhere = base.join("elsewhere");
        fs::create_dir(&elsewhere).unwrap();
        fs::write(elsewhere.join("kept"), "").unwrap();
        fs::remove_dir(&folder).unwrap();
        symlink(&elsewhere, &folder).unwrap();
        make_anew(&folder).unwrap();
        assert!(is_private(), "one that was a link");
        assert!(elsewhere.join("kept").exists());
        let _ = fs::remove_dir_all(&base);
    }

    #[cfg(unix)]
    #[test]
    fn an_appimage_is_replaced_and_started() {
        let folder = env::temp_dir().join(format!("suit-appimage-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        let running = Version::running();
        let to = Version(running.0 + 1, 0, 0);
        let old = folder.join(format!("Suit-{running}-x86_64.AppImage"));
        fs::write(&old, "old").unwrap();
        // The new "AppImage" leaves a mark when it is started.
        let started = folder.join("started");
        let downloaded = folder.join(format!("Suit-{to}-x86_64.AppImage"));
        fs::write(
            &downloaded,
            format!("#!/bin/sh\ntouch '{}'\n", started.display()),
        )
        .unwrap();
        let install = Install::AppImage { file: old.clone() };
        assert_eq!(install.why_not(), None);
        assert_eq!(install.download_folder().as_ref(), Ok(&folder));
        assert!(old.exists(), "what is next to an AppImage stays");
        install.install(&downloaded, to).unwrap();
        assert!(!old.exists(), "the old AppImage is gone");
        for _ in 0..50 {
            if started.exists() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        assert!(started.exists(), "the new one was started");
        let _ = fs::remove_dir_all(&folder);
    }
}
