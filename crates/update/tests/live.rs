//! Against GitHub itself, so not run with the other tests:
//!
//!   cargo test -p suit-update --test live -- --ignored

use suit_update::{Install, Progress, Version, download, latest};

#[test]
#[ignore = "asks GitHub"]
fn the_newest_release_is_found_and_its_files_download_whole() {
    let release = latest().unwrap();
    assert!(release.version >= Version(1, 0, 1), "{:?}", release.version);
    assert!(
        release
            .page
            .starts_with("https://github.com/M-Akram-H/Suit/releases/tag/v")
    );
    let appimage = Install::AppImage {
        file: "/nowhere/Suit.AppImage".into(),
    };
    if std::env::consts::ARCH == "x86_64" {
        let file = appimage
            .file(&release)
            .expect("the release has an AppImage");
        assert!(file.size > 100 << 20, "an AppImage is large: {}", file.size);
        assert!(file.sha256.is_some(), "GitHub gives its SHA-256");
    }

    // The smallest of its files, downloaded and checked.
    let small = release.files.iter().min_by_key(|file| file.size).unwrap();
    let folder = std::env::temp_dir().join(format!("suit-live-{}", std::process::id()));
    let progress = Progress::default();
    let got = download(small, &folder, &progress).unwrap();
    assert_eq!(std::fs::metadata(&got).unwrap().len(), small.size);
    assert_eq!(progress.fraction(), 1.0);

    // A file that is not what GitHub says is refused, and leaves nothing behind.
    let mut wrong = small.clone();
    wrong.sha256 = Some("00".repeat(32));
    wrong.name = format!("wrong-{}", small.name);
    let refused = download(&wrong, &folder, &Progress::default()).unwrap_err();
    assert!(refused.contains("SHA-256"), "{refused}");
    assert!(!folder.join(&wrong.name).exists());
    let left: Vec<_> = std::fs::read_dir(&folder).unwrap().collect();
    assert_eq!(left.len(), 1, "only the good download is there");

    // A download stopped before it starts leaves nothing either.
    let stopped = Progress::default();
    stopped.stop();
    let mut other = small.clone();
    other.name = format!("stopped-{}", small.name);
    assert!(download(&other, &folder, &stopped).is_err());
    assert!(!folder.join(&other.name).exists());
    let _ = std::fs::remove_dir_all(&folder);
}
