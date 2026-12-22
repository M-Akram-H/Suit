//! Downloading a release's file, checked as it comes.

use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};

use sha2::{Digest, Sha256};

use crate::{File, agent};

/// How far a download has come, for showing while it runs: read from one thread while
/// another downloads.
#[derive(Debug, Default)]
pub struct Progress {
    done: AtomicU64,
    whole: AtomicU64,
    /// Set from outside to have the download stop.
    stop: AtomicBool,
}

impl Progress {
    /// The bytes come so far, and how many there are in all.
    pub fn bytes(&self) -> (u64, u64) {
        (
            self.done.load(Ordering::Relaxed),
            self.whole.load(Ordering::Relaxed),
        )
    }

    /// How much has come, from 0 to 1.
    pub fn fraction(&self) -> f32 {
        let (done, whole) = self.bytes();
        match whole {
            0 => 0.0,
            whole => (done as f64 / whole as f64) as f32,
        }
    }

    /// Asks the download to stop. It does so at its next piece, leaving nothing behind.
    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }

    pub fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }
}

/// Downloads `file` into `folder` under its own name, and returns where it is. It is
/// written under another name until it has all come and its size and SHA-256 are as
/// GitHub says, so that a file of that name is always whole. A file whose SHA-256 GitHub
/// does not give cannot be checked, and is not downloaded. `progress` follows it, and can
/// stop it.
pub fn download(file: &File, folder: &Path, progress: &Progress) -> Result<PathBuf, String> {
    let Some(sha256) = &file.sha256 else {
        return Err(format!(
            "GitHub gives no SHA-256 for {}, so Suit cannot check that it arrives as it is there.",
            file.name
        ));
    };
    fs::create_dir_all(folder)
        .map_err(|problem| format!("{} could not be made: {problem}", folder.display()))?;
    let done = folder.join(&file.name);
    let part = folder.join(format!(".{}.part", file.name));
    let fetched = fetch(file, sha256, &part, progress);
    if let Err(problem) = fetched {
        let _ = fs::remove_file(&part);
        return Err(problem);
    }
    fs::rename(&part, &done).map_err(|problem| {
        let _ = fs::remove_file(&part);
        format!("The download could not be put in place: {problem}")
    })?;
    Ok(done)
}

fn fetch(file: &File, sha256: &str, part: &Path, progress: &Progress) -> Result<(), String> {
    progress.whole.store(file.size, Ordering::Relaxed);
    progress.done.store(0, Ordering::Relaxed);
    let mut answer = agent(None)
        .get(&file.url)
        .call()
        .map_err(|problem| format!("The download did not start: {problem}"))?;
    let mut body = answer.body_mut().with_config().limit(u64::MAX).reader();
    let mut written = fs::File::create(part)
        .map_err(|problem| format!("{} could not be written: {problem}", part.display()))?;
    let mut hash = Sha256::new();
    let mut buffer = vec![0; 1 << 16];
    let mut count = 0_u64;
    loop {
        if progress.stopped() {
            return Err("The download was stopped.".to_owned());
        }
        let read = match body.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => read,
            Err(problem) if problem.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(problem) => return Err(format!("The download broke off: {problem}")),
        };
        hash.update(&buffer[..read]);
        written
            .write_all(&buffer[..read])
            .map_err(|problem| format!("The download could not be written: {problem}"))?;
        count += read as u64;
        progress.done.store(count, Ordering::Relaxed);
        if count > file.size {
            return Err("More came than the file has: the download is not the release's.".into());
        }
    }
    written
        .sync_all()
        .map_err(|problem| format!("The download could not be written: {problem}"))?;
    if count != file.size {
        return Err(format!(
            "The download broke off: {count} of {} bytes came.",
            file.size
        ));
    }
    match hex(&hash.finalize()) == sha256 {
        true => Ok(()),
        false => Err("The download is not the file GitHub has: its SHA-256 differs.".to_owned()),
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_is_written_as_github_writes_it() {
        let got = hex(&Sha256::digest(b"abc"));
        assert_eq!(
            got,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn a_file_that_cannot_be_checked_is_not_downloaded() {
        let folder = std::env::temp_dir().join(format!("suit-unchecked-{}", std::process::id()));
        let file = File {
            name: "Suit-9.0.0-Setup.exe".to_owned(),
            url: "http://127.0.0.1:9/nothing".to_owned(),
            size: 10,
            sha256: None,
        };
        let refused = download(&file, &folder, &Progress::default()).unwrap_err();
        assert!(refused.contains("no SHA-256"), "{refused}");
        assert!(!folder.exists(), "it did not even begin");
    }

    #[test]
    fn progress_is_a_fraction_and_can_be_stopped() {
        let progress = Progress::default();
        assert_eq!(progress.fraction(), 0.0);
        progress.whole.store(200, Ordering::Relaxed);
        progress.done.store(50, Ordering::Relaxed);
        assert_eq!(progress.fraction(), 0.25);
        assert!(!progress.stopped());
        progress.stop();
        assert!(progress.stopped());
    }
}
