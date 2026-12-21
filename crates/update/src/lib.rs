//! Suit keeping itself up to date. It asks GitHub which release of Suit is the newest; if
//! that is newer than the Suit that runs, it can download the installer made for the way
//! this Suit was installed, check that it arrived whole, and install it, after which Suit
//! starts again with the deck that was open.
//!
//! - [`latest`] asks GitHub for the newest release, [`Version`] compares it with this one.
//! - [`Install`] is how this Suit was installed, and so which file updates it and how.
//! - [`download`] fetches that file, checking its size and its SHA-256 as GitHub gives it.
//! - [`Install::install`] puts it in place and starts what finishes the work once Suit has
//!   closed. [`note_restart`] and [`take_restart`] carry the open deck across.
//! - [`Schedule`] keeps the asking to once a day.
//!
//! Nothing about the person is sent: GitHub is asked for a public page, as a browser would.

mod download;
mod install;
mod note;

use std::{fmt, sync::Arc, time::Duration};

use serde::Deserialize;

pub use crate::{
    download::{Progress, download},
    install::Install,
    note::{Restarted, Schedule, note_restart, take_restart},
};

/// Where Suit's releases are published.
pub const REPOSITORY: &str = "M-Akram-H/Suit";

/// The page of all of Suit's releases, for downloading one by hand.
pub fn releases_page() -> String {
    format!("https://github.com/{REPOSITORY}/releases")
}

/// A version of Suit: three numbers, as in `1.0.1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version(pub u64, pub u64, pub u64);

impl Version {
    /// The Suit that is running.
    pub fn running() -> Version {
        Version::parse(env!("CARGO_PKG_VERSION")).expect("Suit's version is three numbers")
    }

    /// Reads `1.2.3`, also as a tag writes it (`v1.2.3`). A number left out is 0; anything
    /// after the numbers, as in `1.2.0-rc1`, makes it no version.
    pub fn parse(text: &str) -> Option<Version> {
        let text = text.trim();
        let text = text.strip_prefix('v').unwrap_or(text);
        let mut numbers = [0; 3];
        let mut parts = text.split('.');
        for number in &mut numbers {
            match parts.next() {
                Some(part) if !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()) => {
                    *number = part.parse().ok()?;
                }
                Some(_) => return None,
                None => break,
            }
        }
        if parts.next().is_some() || text.is_empty() {
            return None;
        }
        Some(Version(numbers[0], numbers[1], numbers[2]))
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

/// A release of Suit, as GitHub describes it.
#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: Version,
    /// Its page on GitHub: what is new in it, and its files.
    pub page: String,
    /// What it says about itself, in Markdown.
    pub notes: String,
    pub files: Vec<File>,
}

/// One of a release's files.
#[derive(Clone, Debug, PartialEq)]
pub struct File {
    pub name: String,
    pub url: String,
    /// In bytes.
    pub size: u64,
    /// Its SHA-256 in hexadecimal, where GitHub gives it.
    pub sha256: Option<String>,
}

/// Reads a release from what GitHub's API says of it. A draft or a pre-release is no
/// release to update to, and is refused, as is one whose tag is not a version.
pub fn read_release(json: &str) -> Result<Release, String> {
    #[derive(Deserialize)]
    struct Given {
        tag_name: String,
        html_url: String,
        #[serde(default)]
        body: Option<String>,
        #[serde(default)]
        draft: bool,
        #[serde(default)]
        prerelease: bool,
        #[serde(default)]
        assets: Vec<GivenFile>,
    }
    #[derive(Deserialize)]
    struct GivenFile {
        name: String,
        browser_download_url: String,
        size: u64,
        #[serde(default)]
        digest: Option<String>,
    }
    let given: Given = serde_json::from_str(json)
        .map_err(|problem| format!("GitHub's answer could not be read: {problem}"))?;
    if given.draft || given.prerelease {
        return Err(format!("{} is not a finished release.", given.tag_name));
    }
    let version = Version::parse(&given.tag_name)
        .ok_or_else(|| format!("The newest release, {}, has no version.", given.tag_name))?;
    let files = given
        .assets
        .into_iter()
        .map(|file| File {
            sha256: file
                .digest
                .and_then(|digest| digest.strip_prefix("sha256:").map(str::to_ascii_lowercase)),
            name: file.name,
            url: file.browser_download_url,
            size: file.size,
        })
        .collect();
    Ok(Release {
        version,
        page: given.html_url,
        notes: given.body.unwrap_or_default(),
        files,
    })
}

/// Asks GitHub for the newest release of Suit. Takes a few seconds at most; without a
/// connection it says so.
pub fn latest() -> Result<Release, String> {
    let url = format!("https://api.github.com/repos/{REPOSITORY}/releases/latest");
    let mut answer = agent(Some(Duration::from_secs(20)))
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|problem| match problem {
            ureq::Error::StatusCode(404) => "Suit has no releases yet.".to_owned(),
            ureq::Error::StatusCode(403 | 429) => {
                "GitHub asks to wait a while before asking again.".to_owned()
            }
            other => format!("GitHub could not be reached: {other}"),
        })?;
    let text = answer
        .body_mut()
        .with_config()
        .limit(4 << 20)
        .read_to_string()
        .map_err(|problem| format!("GitHub's answer was cut short: {problem}"))?;
    read_release(&text)
}

/// What talks to GitHub: with the certificates the system trusts, so that a network which
/// inspects connections with its own works too, and through the proxy the system names.
/// `whole` limits how long a request may take in all; a download is not limited.
pub(crate) fn agent(whole: Option<Duration>) -> ureq::Agent {
    use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
    // ring rather than rustls's default, aws-lc-rs, which needs CMake and an assembler to
    // be built for Windows. ring lacks only post-quantum key exchange, which a public file
    // checked against its SHA-256 has no need of.
    #[allow(deprecated)]
    let crypto = Arc::new(rustls::crypto::ring::default_provider());
    let tls = TlsConfig::builder()
        .provider(TlsProvider::Rustls)
        .root_certs(RootCerts::PlatformVerifier)
        .unversioned_rustls_crypto_provider(crypto)
        .build();
    ureq::Agent::config_builder()
        .tls_config(tls)
        .user_agent(format!("Suit/{}", Version::running()))
        .timeout_global(whole)
        .timeout_connect(Some(Duration::from_secs(20)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .build()
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_read_and_compared() {
        assert_eq!(Version::parse("1.0.1"), Some(Version(1, 0, 1)));
        assert_eq!(Version::parse("v2.10.0"), Some(Version(2, 10, 0)));
        assert_eq!(Version::parse("v1.2"), Some(Version(1, 2, 0)));
        assert_eq!(Version::parse("1.2.0-rc1"), None);
        assert_eq!(Version::parse("1.2.3.4"), None);
        assert_eq!(Version::parse(""), None);
        assert_eq!(Version::parse("v"), None);
        assert!(Version(1, 10, 0) > Version(1, 9, 9));
        assert!(Version(2, 0, 0) > Version(1, 99, 99));
        assert_eq!(Version(1, 0, 1).to_string(), "1.0.1");
        assert!(Version::running() >= Version(1, 0, 1));
    }

    #[test]
    fn a_release_is_read_from_github() {
        let json = r#"{
            "tag_name": "v1.2.0",
            "html_url": "https://github.com/M-Akram-H/Suit/releases/tag/v1.2.0",
            "body": "What is new",
            "draft": false,
            "prerelease": false,
            "assets": [
                {"name": "Suit-1.2.0-Setup.exe", "size": 10,
                 "browser_download_url": "https://example.com/setup.exe",
                 "digest": "sha256:ABCDEF"},
                {"name": "Suit-1.2.0-x86_64.AppImage", "size": 20,
                 "browser_download_url": "https://example.com/suit.AppImage"}
            ]
        }"#;
        let release = read_release(json).unwrap();
        assert_eq!(release.version, Version(1, 2, 0));
        assert_eq!(release.notes, "What is new");
        assert_eq!(release.files.len(), 2);
        assert_eq!(release.files[0].sha256.as_deref(), Some("abcdef"));
        assert_eq!(release.files[1].sha256, None);
        assert_eq!(release.files[1].size, 20);

        let early = json.replace(r#""prerelease": false"#, r#""prerelease": true"#);
        assert!(read_release(&early).is_err());
        let unversioned = json.replace("v1.2.0\"", "nightly\"");
        assert!(read_release(&unversioned).is_err());
        assert!(read_release("not json").is_err());
    }
}
