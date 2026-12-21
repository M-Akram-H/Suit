//! A website that only those who know its password can watch.
//!
//! A website is a folder of files that any host hands to anyone who asks, so nothing the
//! host does can keep the slides private: they are encrypted instead. The videos, the
//! pictures, the PDF and the description of the deck (with the notes) are written
//! encrypted, and the player decrypts them in the browser once it is given the password.
//! Without it, the files are noise.
//!
//! The password is stretched into keys with PBKDF2-HMAC-SHA256, and every file is
//! encrypted with AES-256-GCM: what the browser's own Web Crypto does, so the player needs
//! no library. A file's nonce is derived from what is in it (an HMAC of it under a key of
//! its own, as in AES-GCM-SIV), so the same file comes out the same way every time. With
//! the same password and salt, exporting again after a small change makes new files only
//! for the slides that changed, and a host, or a repository, gets only those.

use std::{fs, num::NonZeroU32, path::Path};

use base64::{Engine, engine::general_purpose::STANDARD};
use ring::{
    aead::{AES_256_GCM, Aad, LessSafeKey, NONCE_LEN, Nonce, UnboundKey},
    digest, hmac, pbkdf2,
    rand::{SecureRandom, SystemRandom},
};
use serde::{Deserialize, Serialize};

/// How many rounds of PBKDF2 a password goes through: what OWASP asks for with SHA-256.
/// Under a second in a phone's browser, and each guess of an attacker costs as much.
pub const ITERATIONS: u32 = 600_000;

/// What the player is told in `deck.js` about a locked deck. The version says how it was
/// locked, should that ever change.
pub const VERSION: u32 = 1;

/// What an encrypted file's name ends with.
pub const ENDING: &str = ".locked";

const SALT_LEN: usize = 16;
const KEY_LEN: usize = 32;

/// The keys of one locked website.
pub struct Lock {
    salt: [u8; SALT_LEN],
    iterations: u32,
    cipher: LessSafeKey,
    nonces: hmac::Key,
}

/// A locked deck, as `deck.js` holds it.
#[derive(Serialize, Deserialize)]
pub struct Locked {
    pub version: u32,
    pub iterations: u32,
    /// The salt, in base64.
    pub salt: String,
    /// The deck's description, encrypted, in base64.
    pub deck: String,
}

impl Lock {
    /// Keys for `password` with a salt of their own.
    pub fn new(password: &str) -> Result<Lock, String> {
        let mut salt = [0; SALT_LEN];
        SystemRandom::new()
            .fill(&mut salt)
            .map_err(|_| "this computer gave no random numbers to lock the website with")?;
        Ok(Lock::with_salt(password, salt, ITERATIONS))
    }

    /// The keys `password` makes with `salt`.
    pub fn with_salt(password: &str, salt: [u8; SALT_LEN], iterations: u32) -> Lock {
        let rounds = NonZeroU32::new(iterations).unwrap_or(NonZeroU32::MIN);
        let mut keys = [0; 2 * KEY_LEN];
        pbkdf2::derive(
            pbkdf2::PBKDF2_HMAC_SHA256,
            rounds,
            &salt,
            password.as_bytes(),
            &mut keys,
        );
        let (cipher, nonces) = keys.split_at(KEY_LEN);
        let cipher = UnboundKey::new(&AES_256_GCM, cipher).expect("a key of the right length");
        Lock {
            salt,
            iterations: rounds.get(),
            cipher: LessSafeKey::new(cipher),
            nonces: hmac::Key::new(hmac::HMAC_SHA256, nonces),
        }
    }

    /// The keys to lock the website in `folder` with: those it was locked with last time,
    /// if that was with this password, so that what has not changed stays as it was.
    pub fn for_folder(password: &str, folder: &Path) -> Result<Lock, String> {
        let before = fs::read_to_string(folder.join("deck.js")).unwrap_or_default();
        if let Some(locked) = read_deck_js(&before)
            && locked.version == VERSION
            && locked.iterations == ITERATIONS
            && let Ok(salt) = STANDARD.decode(&locked.salt)
            && let Ok(salt) = <[u8; SALT_LEN]>::try_from(salt)
            && let Ok(deck) = STANDARD.decode(&locked.deck)
        {
            let lock = Lock::with_salt(password, salt, locked.iterations);
            if lock.open(&deck).is_some() {
                return Ok(lock);
            }
        }
        Lock::new(password)
    }

    /// `plain`, encrypted: the nonce, then what it became, then the tag.
    pub fn seal(&self, plain: &[u8]) -> Vec<u8> {
        let mac = hmac::sign(&self.nonces, plain);
        let nonce: [u8; NONCE_LEN] = mac.as_ref()[..NONCE_LEN]
            .try_into()
            .expect("an HMAC-SHA256 is longer than a nonce");
        let mut sealed = Vec::with_capacity(NONCE_LEN + plain.len() + AES_256_GCM.tag_len());
        sealed.extend_from_slice(&nonce);
        sealed.extend_from_slice(plain);
        let mut text = sealed.split_off(NONCE_LEN);
        self.cipher
            .seal_in_place_append_tag(Nonce::assume_unique_for_key(nonce), Aad::empty(), &mut text)
            .expect("AES-GCM seals anything short of 64 GB");
        sealed.append(&mut text);
        sealed
    }

    /// What [`Lock::seal`] sealed, if these are the keys it was sealed with.
    pub fn open(&self, sealed: &[u8]) -> Option<Vec<u8>> {
        if sealed.len() < NONCE_LEN + AES_256_GCM.tag_len() {
            return None;
        }
        let (nonce, text) = sealed.split_at(NONCE_LEN);
        let nonce = Nonce::try_assume_unique_for_key(nonce).ok()?;
        let mut text = text.to_vec();
        let plain = self
            .cipher
            .open_in_place(nonce, Aad::empty(), &mut text)
            .ok()?;
        Some(plain.to_vec())
    }

    /// The deck's description, locked, as `deck.js` holds it.
    pub fn lock_deck(&self, json: &str) -> Locked {
        Locked {
            version: VERSION,
            iterations: self.iterations,
            salt: STANDARD.encode(self.salt),
            deck: STANDARD.encode(self.seal(json.as_bytes())),
        }
    }
}

/// The name an encrypted file goes by: where `plain` was, named after what the file now
/// holds, so that a browser or host may keep a copy for good, and with the kind of file
/// it was before [`ENDING`], so the player knows what it decrypts. `videos/01-3fa…e1.mp4`
/// becomes `videos/9c1…04.mp4.locked`.
pub fn sealed_name(plain: &str, sealed: &[u8]) -> String {
    let (folder, file) = plain.rsplit_once('/').unwrap_or(("", plain));
    let kind = file.rsplit_once('.').map_or("", |(_, kind)| kind);
    let digest = digest::digest(&digest::SHA256, sealed);
    let name: String = digest.as_ref()[..8]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let folder = match folder {
        "" => String::new(),
        folder => format!("{folder}/"),
    };
    match kind {
        "" => format!("{folder}{name}{ENDING}"),
        kind => format!("{folder}{name}.{}{ENDING}", kind.to_ascii_lowercase()),
    }
}

/// What `deck.js` says about a locked deck, if it is one.
pub fn read_deck_js(text: &str) -> Option<Locked> {
    #[derive(Deserialize)]
    struct Wrapped {
        locked: Locked,
    }
    let (_, json) = text.split_once("window.SUIT_DECK =")?;
    let json = json.trim().strip_suffix(';')?;
    serde_json::from_str::<Wrapped>(json)
        .ok()
        .map(|wrapped| wrapped.locked)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Few rounds, so the tests are quick; the rounds change nothing else.
    fn keys(password: &str, salt: u8) -> Lock {
        Lock::with_salt(password, [salt; SALT_LEN], 1000)
    }

    #[test]
    fn what_is_sealed_opens_with_the_same_password_alone() {
        let lock = keys("correct horse", 1);
        let sealed = lock.seal(b"the first slide");
        assert_eq!(sealed.len(), 12 + 15 + 16);
        assert!(!sealed.windows(5).any(|part| part == b"first"));
        assert_eq!(lock.open(&sealed).as_deref(), Some(&b"the first slide"[..]));
        assert!(keys("correct horse!", 1).open(&sealed).is_none());
        assert!(keys("correct horse", 2).open(&sealed).is_none());
        let mut changed = sealed.clone();
        changed[20] ^= 1;
        assert!(lock.open(&changed).is_none(), "a changed file is refused");
        assert!(lock.open(&sealed[..10]).is_none());
        assert_eq!(lock.open(&lock.seal(b"")).as_deref(), Some(&b""[..]));
    }

    #[test]
    fn the_same_file_is_sealed_the_same_way_and_another_another_way() {
        let lock = keys("pw", 1);
        assert_eq!(lock.seal(b"slide one"), lock.seal(b"slide one"));
        let (one, two) = (lock.seal(b"slide one"), lock.seal(b"slide two"));
        assert_ne!(one[..12], two[..12], "each file has a nonce of its own");
    }

    /// The same keys as the browser's Web Crypto makes: PBKDF2-HMAC-SHA256 of 64 bytes, the
    /// first 32 of them the AES key and the rest the HMAC key of the nonces. Worked out with
    /// the Web Crypto of Node, which is the browser's.
    #[test]
    fn the_keys_are_those_the_browser_makes() {
        let lock = Lock::with_salt("pässword", [7; SALT_LEN], 1000);
        let sealed = lock.seal(b"Suit");
        assert_eq!(
            STANDARD.encode(&sealed),
            "jb597UfNw93At6ciejXFUhWjRHdc14peH3l4+VvK9rk="
        );
    }

    #[test]
    fn an_encrypted_file_is_named_after_what_it_holds() {
        let name = sealed_name("videos/01-abc.MP4", b"x");
        assert!(
            name.starts_with("videos/") && name.ends_with(".mp4.locked"),
            "{name}"
        );
        assert_eq!(name.len(), "videos/".len() + 16 + ".mp4.locked".len());
        assert_ne!(name, sealed_name("videos/01-abc.mp4", b"y"));
        assert!(sealed_name("slides.pdf", b"x").ends_with(".pdf.locked"));
        assert!(!sealed_name("slides.pdf", b"x").contains('/'));
    }

    #[test]
    fn the_salt_is_kept_while_the_password_is() {
        let folder = std::env::temp_dir().join(format!("suit-lock-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        let first = Lock::for_folder("secret", &folder).unwrap();
        let locked = serde_json::to_string(&first.lock_deck("{}")).unwrap();
        fs::write(
            folder.join("deck.js"),
            format!("// Suit\nwindow.SUIT_DECK = {{\"locked\": {locked}}};\n"),
        )
        .unwrap();
        let read = read_deck_js(&fs::read_to_string(folder.join("deck.js")).unwrap()).unwrap();
        assert_eq!(read.salt, STANDARD.encode(first.salt));
        let again = Lock::for_folder("secret", &folder).unwrap();
        assert_eq!(again.salt, first.salt);
        assert_eq!(again.seal(b"a"), first.seal(b"a"));
        let other = Lock::for_folder("another", &folder).unwrap();
        assert_ne!(other.salt, first.salt);
        let _ = fs::remove_dir_all(&folder);
    }
}
