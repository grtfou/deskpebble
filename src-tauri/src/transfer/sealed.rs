//! The encrypted export file (`.dpbackup`):
//!
//! | `DPB1` | format 1 | key derivation 1 | rounds (4, big-endian) | salt (16) | nonce (12) | AES-256-GCM |
//!
//! The key is PBKDF2-HMAC-SHA256 of the password as UTF-8 (the page has put
//! it in Unicode NFC, see `src/shared/api.ts`). The 38 bytes before the
//! ciphertext are its additional authenticated data, so any change to the
//! file makes it fail to open.

use aes_gcm::aead::{Aead, Payload};
use aes_gcm::{Aes256Gcm, KeyInit, Nonce};
use sha2::Sha256;

const MAGIC: &[u8; 4] = b"DPB1";
const FORMAT: u8 = 1;
const PBKDF2_SHA256: u8 = 1;
const ROUNDS: u32 = 600_000;
/// A file that asks for more would keep the computer busy for long.
const MAX_ROUNDS: u32 = 5_000_000;
const SALT: std::ops::Range<usize> = 10..26;
const NONCE: std::ops::Range<usize> = 26..38;
const HEADER_BYTES: usize = 38;
const TAG_BYTES: usize = 16;

/// Larger than any real export; an import is untrusted input.
pub const MAX_FILE_BYTES: usize = 20 * 1024 * 1024;
/// The most an export can hold, so that every export can be imported again.
pub const MAX_PLAIN_BYTES: usize = MAX_FILE_BYTES - HEADER_BYTES - TAG_BYTES;

/// Encrypts `plain` with a new salt and nonce, and opens the result again
/// before returning it: a file that cannot be read back is never written.
pub fn seal(plain: &[u8], password: &str) -> Result<Vec<u8>, String> {
    if plain.len() > MAX_PLAIN_BYTES {
        return Err("too large to import again".into());
    }
    let mut file = Vec::with_capacity(HEADER_BYTES + plain.len() + TAG_BYTES);
    file.extend_from_slice(MAGIC);
    file.extend_from_slice(&[FORMAT, PBKDF2_SHA256]);
    file.extend_from_slice(&ROUNDS.to_be_bytes());
    let mut random = [0; SALT.end - SALT.start + NONCE.end - NONCE.start];
    getrandom::fill(&mut random).map_err(|e| e.to_string())?;
    file.extend_from_slice(&random);

    let cipher = cipher(password, &file[SALT], ROUNDS);
    let sealed = cipher.encrypt(&nonce(&file), Payload { msg: plain, aad: &file }).map_err(|e| e.to_string())?;
    file.extend_from_slice(&sealed);
    if decrypt(&file, &cipher).as_deref() != Some(plain) {
        return Err("the export does not open again".into());
    }
    Ok(file)
}

/// Whether a file can be an export at all: told before the password is asked.
pub fn may_be_export(file: &[u8]) -> bool {
    (HEADER_BYTES + TAG_BYTES..=MAX_FILE_BYTES).contains(&file.len()) && file.starts_with(MAGIC)
}

/// `None` for a wrong password and for any damage, alike.
pub fn open(file: &[u8], password: &str) -> Option<Vec<u8>> {
    if !may_be_export(file) || file[4..6] != [FORMAT, PBKDF2_SHA256] {
        return None;
    }
    let rounds = u32::from_be_bytes(file[6..10].try_into().ok()?);
    if !(ROUNDS..=MAX_ROUNDS).contains(&rounds) {
        return None;
    }
    decrypt(file, &cipher(password, &file[SALT], rounds))
}

fn cipher(password: &str, salt: &[u8], rounds: u32) -> Aes256Gcm {
    let mut key = [0; 32];
    pbkdf2::pbkdf2_hmac::<Sha256>(password.as_bytes(), salt, rounds, &mut key);
    Aes256Gcm::new(&key.into())
}

/// The nonce in a header that is complete.
fn nonce(file: &[u8]) -> Nonce<aes_gcm::aead::consts::U12> {
    let mut nonce = [0; NONCE.end - NONCE.start];
    nonce.copy_from_slice(&file[NONCE]);
    nonce.into()
}

/// `file` is at least as long as an empty export.
fn decrypt(file: &[u8], cipher: &Aes256Gcm) -> Option<Vec<u8>> {
    let (header, sealed) = file.split_at(HEADER_BYTES);
    cipher.decrypt(&nonce(file), Payload { msg: sealed, aad: header }).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PASSWORD: &str = "correct horse battery";
    const PLAIN: &[u8] = "{\"events\": \"中文\"}".as_bytes();

    // Several tests, because each key takes seconds in a debug build and
    // tests run side by side.

    #[test]
    fn what_is_sealed_opens_again() {
        let file = seal(PLAIN, PASSWORD).unwrap();
        assert_eq!(file.len(), 38 + PLAIN.len() + 16);
        assert_eq!(file[..10], *b"DPB1\x01\x01\x00\x09\x27\xc0");
        assert!(may_be_export(&file));
        assert_eq!(open(&file, PASSWORD).as_deref(), Some(PLAIN));
    }

    #[test]
    fn a_wrong_password_opens_nothing() {
        let file = seal(PLAIN, PASSWORD).unwrap();
        assert_eq!(open(&file, "correct horse battery!"), None);
        assert_eq!(open(&file, ""), None);
    }

    #[test]
    fn each_file_has_its_own_salt_and_nonce() {
        let (a, b) = (seal(PLAIN, PASSWORD).unwrap(), seal(PLAIN, PASSWORD).unwrap());
        assert_ne!(a[SALT], b[SALT]);
        assert_ne!(a[NONCE], b[NONCE]);
    }

    fn changed(file: &[u8], at: usize) -> Vec<u8> {
        let mut changed = file.to_vec();
        changed[at] ^= 1;
        changed
    }

    #[test]
    fn a_changed_or_cut_file_does_not_open() {
        let file = seal(PLAIN, PASSWORD).unwrap();
        // The magic, the versions and far too many rounds: refused before
        // any key is worked out.
        for at in [0, 3, 4, 5, 6] {
            assert_eq!(open(&changed(&file, at), PASSWORD), None, "byte {at}");
        }
        for length in [0, 3, 10, 53] {
            assert_eq!(open(&file[..length], PASSWORD), None, "cut to {length}");
        }
        for rounds in [0, ROUNDS - 1, MAX_ROUNDS + 1, u32::MAX] {
            let mut changed = file.clone();
            changed[6..10].copy_from_slice(&rounds.to_be_bytes());
            assert_eq!(open(&changed, PASSWORD), None, "{rounds} rounds");
        }
        // With the right key: every other byte counts, the header's too.
        let cipher = cipher(PASSWORD, &file[SALT], ROUNDS);
        assert_eq!(decrypt(&file, &cipher).as_deref(), Some(PLAIN));
        for at in 0..file.len() {
            assert_eq!(decrypt(&changed(&file, at), &cipher), None, "byte {at}");
        }
        for length in 54..file.len() {
            assert_eq!(decrypt(&file[..length], &cipher), None, "cut to {length}");
        }
    }

    #[test]
    fn changed_rounds_or_salt_give_another_key() {
        let file = seal(PLAIN, PASSWORD).unwrap();
        for at in [9, 10, 25] {
            assert_eq!(open(&changed(&file, at), PASSWORD), None, "byte {at}");
        }
    }

    #[test]
    fn a_file_made_by_other_tools_opens() {
        // Made with Python's hashlib (the key) and Node's AES-256-GCM.
        let hex = "445042310101000927c06465666768696a6b6c6d6e6f70717273c8c9cacbcccdcecfd0d1d2d3\
                   21c22f2bde85f69f999b5afd618fb555ff0df13f5ba8875d0346ce21afd1cc3813597521e51231";
        let file: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()).collect();
        let plain = open(&file, "這是測試用的密碼 na\u{ef}ve 123").unwrap();
        assert_eq!(String::from_utf8(plain).unwrap(), "{\"測試\":\"DeskPebble\"}");
    }

    #[test]
    fn too_large_a_file_is_refused() {
        assert!(seal(&vec![0; MAX_PLAIN_BYTES + 1], PASSWORD).is_err());
        let mut file = MAGIC.to_vec();
        file.resize(MAX_FILE_BYTES, 0);
        assert!(may_be_export(&file));
        file.push(0);
        assert!(!may_be_export(&file));
        assert!(!may_be_export(b"%PDF-1.7 and some more text to make it long enough, about sixty bytes"));
    }
}
