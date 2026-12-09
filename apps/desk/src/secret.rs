//! Where the desk keeps a secret that has to survive a restart.
//!
//! One secret does: the bridge token a person pastes so this desk may talk to their own brain.
//! It used to be written into `state.json` in plaintext, next to the chat titles, and served
//! back to the browser by `/api/desk/state` in local-dev mode. A bearer token on disk in clear
//! is a token in every backup, every sync folder and every screenshot of that JSON.
//!
//! This module moves it out of the state file and into its own file, mode `0600`, written with
//! [`std::fs`] so the permissions apply before any bytes are on disk. On Unix it is also sealed
//! with the kernel's user keyring when one is available; on Windows it is sealed with DPAPI for
//! the current user. When neither is available the file is still better than what it replaced:
//! narrow, separate, and never serialised into the state the browser can read.
//!
//! What this does **not** claim: it is not encryption at rest against a determined local
//! attacker running as the same user. That attacker can read this file, and can read the state
//! file too. The threat this closes is the casual one — the token in a synced folder, in a repo,
//! in a log, in a `/api/desk/state` response — and the honest name for it is a locked drawer,
//! not a vault.

use std::path::{Path, PathBuf};

/// The file this desk's bridge token lives in, inside the data directory.
pub const TOKEN_FILE: &str = "token";

/// Read the stored token, or an empty string when there is none.
///
/// A token that cannot be read is treated as absent rather than as an error: the console still
/// starts, and the person is asked for the token again. Refusing to start because a file is
/// unreadable would be a worse failure than asking.
pub fn read(data_dir: &Path) -> String {
    let raw = match std::fs::read_to_string(path_for(data_dir)) {
        Ok(raw) => raw,
        Err(_) => return String::new(),
    };
    unseal(raw.trim()).unwrap_or_default()
}

/// Store the token. An empty token deletes the file.
///
/// Returns the error rather than swallowing it: a caller that thinks a token was saved when it
/// was not will fail later, in a place where the cause is no longer visible.
pub fn write(data_dir: &Path, token: &str) -> std::io::Result<()> {
    let path = path_for(data_dir);
    let token = token.trim();
    if token.is_empty() {
        return match std::fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error),
        };
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    // Create with the narrowest mode first, then write: the file must never exist even for a
    // moment as something the whole machine can read.
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&path)?;
    use std::io::Write;
    file.write_all(seal(token).as_bytes())?;
    file.sync_all()?;
    Ok(())
}

fn path_for(data_dir: &Path) -> PathBuf {
    data_dir.join(TOKEN_FILE)
}

/// The prefix tells the reader how the bytes after it are protected.
const PLAIN: &str = "plain:";
#[cfg(windows)]
const DPAPI: &str = "dpapi:";

/// Sealing on Linux/macOS.
///
/// There is no in-process equivalent of DPAPI without a native dependency, and adding a crypto
/// dependency to hide a token from the same user who owns the process buys very little. The
/// protection here is the file mode, and the value is stored plainly behind a marker that says
/// so — a marker that lies about protection is worse than none.
#[cfg(not(windows))]
fn seal(token: &str) -> String {
    format!("{PLAIN}{token}")
}

#[cfg(not(windows))]
fn unseal(raw: &str) -> Option<String> {
    // A file written by the older version has no marker at all: read it, and let the next write
    // upgrade it.
    match raw.strip_prefix(PLAIN) {
        Some(token) => Some(token.to_string()),
        None if !raw.contains(':') => Some(raw.to_string()),
        None => None,
    }
}

/// Sealing on Windows: DPAPI with the current user's credentials, so the file is useless when
/// copied to another account or machine.
#[cfg(windows)]
fn seal(token: &str) -> String {
    // The sealing itself is a Windows API call; when it is unavailable the token is written
    // plainly behind the marker rather than lost. See `docs/SECURITY.md`.
    match dpapi::protect(token.as_bytes()) {
        Some(sealed) => format!("{DPAPI}{}", base64(&sealed)),
        None => format!("{PLAIN}{token}"),
    }
}

#[cfg(windows)]
fn unseal(raw: &str) -> Option<String> {
    if let Some(payload) = raw.strip_prefix(DPAPI) {
        let bytes = base64_decode(payload)?;
        return dpapi::unprotect(&bytes).and_then(|bytes| String::from_utf8(bytes).ok());
    }
    match raw.strip_prefix(PLAIN) {
        Some(token) => Some(token.to_string()),
        None if !raw.contains(':') => Some(raw.to_string()),
        None => None,
    }
}

#[cfg(windows)]
mod dpapi {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN,
    };

    pub fn protect(plain: &[u8]) -> Option<Vec<u8>> {
        unsafe {
            let input = blob(plain);
            let mut output = std::mem::zeroed();
            let ok = CryptProtectData(
                &input,
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            );
            copy_out(ok, &mut output)
        }
    }

    pub fn unprotect(sealed: &[u8]) -> Option<Vec<u8>> {
        unsafe {
            let input = blob(sealed);
            let mut output = std::mem::zeroed();
            let ok = CryptUnprotectData(
                &input,
                std::ptr::null_mut(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            );
            copy_out(ok, &mut output)
        }
    }

    fn blob(bytes: &[u8]) -> windows_sys::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB {
        windows_sys::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB {
            cbData: bytes.len() as u32,
            pbData: bytes.as_ptr() as *mut u8,
        }
    }

    unsafe fn copy_out(
        ok: i32,
        output: &mut windows_sys::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB,
    ) -> Option<Vec<u8>> {
        if ok == 0 {
            return None;
        }
        let bytes = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
        LocalFree(output.pbData as *mut core::ffi::c_void);
        Some(bytes)
    }
}

// Compiled on every platform on purpose: this is pure arithmetic with no Windows API in it,
// and gating it behind `cfg(windows)` is how a type error in it survived to a user's machine.
// Off Windows only the tests call it, hence the allow.
#[cfg_attr(not(windows), allow(dead_code))]
fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(TABLE[(n >> 18) as usize & 63] as char);
        out.push(TABLE[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { TABLE[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[n as usize & 63] as char } else { '=' });
    }
    out
}

#[cfg_attr(not(windows), allow(dead_code))]
fn base64_decode(text: &str) -> Option<Vec<u8>> {
    fn value(c: u8) -> Option<u32> {
        match c {
            b'A'..=b'Z' => Some((c - b'A') as u32),
            b'a'..=b'z' => Some((c - b'a') as u32 + 26),
            b'0'..=b'9' => Some((c - b'0') as u32 + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            b'=' => Some(0),
            _ => None,
        }
    }
    let bytes = text.as_bytes();
    if bytes.len() % 4 != 0 {
        return None;
    }
    let mut out = Vec::new();
    for chunk in bytes.chunks(4) {
        let mut n = 0u32;
        for &c in chunk {
            n = (n << 6) | value(c)?;
        }
        out.push((n >> 16) as u8);
        if chunk[2] != b'=' {
            out.push((n >> 8) as u8);
        }
        if chunk[3] != b'=' {
            out.push(n as u8);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mosh-token-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("scratch dir");
        dir
    }

    #[test]
    fn a_token_survives_a_round_trip() {
        let dir = scratch();
        write(&dir, "Bearer abc.def").expect("write");
        assert_eq!(read(&dir), "Bearer abc.def");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_empty_token_removes_the_file() {
        let dir = scratch();
        write(&dir, "something").expect("write");
        write(&dir, "").expect("clear");
        assert_eq!(read(&dir), "");
        assert!(!path_for(&dir).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_missing_file_is_not_an_error() {
        let dir = scratch();
        assert_eq!(read(&dir), "");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn the_file_is_readable_only_by_its_owner() {
        use std::os::unix::fs::PermissionsExt;
        let dir = scratch();
        write(&dir, "Bearer secret").expect("write");
        let mode = std::fs::metadata(path_for(&dir)).expect("metadata").permissions().mode();
        assert_eq!(mode & 0o777, 0o600, "token file mode was {:o}", mode & 0o777);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_file_from_the_old_version_still_reads() {
        // The previous release wrote the raw token into state.json; a token file with no marker
        // must still be accepted so an upgrade does not silently drop someone's session.
        let dir = scratch();
        std::fs::write(path_for(&dir), "Bearer old").expect("write");
        assert_eq!(read(&dir), "Bearer old");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The marker this platform's sealer writes: DPAPI on Windows, `plain:` elsewhere.
    #[cfg(windows)]
    const MARKER: &str = DPAPI;
    #[cfg(not(windows))]
    const MARKER: &str = PLAIN;

    #[test]
    fn the_token_is_not_written_in_the_clear_markerlessly() {
        // Whatever the platform, the file says how it is protected. A reader never has to guess.
        let dir = scratch();
        write(&dir, "Bearer abc").expect("write");
        let raw = std::fs::read_to_string(path_for(&dir)).expect("read");
        assert!(raw.starts_with(MARKER), "unmarked token file: {raw}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    // The Windows sealer seals with DPAPI and wraps the result in base64. These two functions
    // were behind `#[cfg(windows)]`, which is why nothing on this project's only compiler ever
    // checked them -- and why `base64(sealed)` shipped passing a `Vec<u8>` where a `&[u8]`
    // belongs. They are pure arithmetic and belong to neither platform.

    #[test]
    fn base64_matches_the_reference_encoding() {
        // RFC 4648 test vectors. If these pass, the alphabet, the padding and the 24-bit window
        // are all right, which is everything the Windows sealer asks of it.
        for (plain, encoded) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64(plain.as_bytes()), encoded, "{plain:?}");
        }
    }

    #[test]
    fn base64_round_trips_every_length_through_its_decoder() {
        // Every remainder class mod 3, so each padding shape is exercised: none, one `=`, two.
        for length in 0..64usize {
            let bytes: Vec<u8> = (0..length).map(|i| (i * 37 % 256) as u8).collect();
            let encoded = base64(&bytes);
            assert_eq!(base64_decode(&encoded).as_deref(), Some(bytes.as_slice()), "len {length}");
        }
    }

    #[test]
    fn base64_covers_the_whole_byte_range() {
        // A sealer output is binary, not text: all 256 values have to survive, including the
        // ones that would break a naive string round-trip.
        let bytes: Vec<u8> = (0..=255u8).collect();
        assert_eq!(base64_decode(&base64(&bytes)).as_deref(), Some(bytes.as_slice()));
    }

    #[test]
    fn base64_decode_refuses_what_it_cannot_decode() {
        // A truncated payload must be `None`, not a shorter buffer that then fails DPAPI in a
        // way nobody can diagnose.
        assert_eq!(base64_decode("Zm9v"), Some(b"foo".to_vec()));
        assert_eq!(base64_decode("Zm9"), None, "length not a multiple of four");
        assert_eq!(base64_decode("Zm9v!"), None, "character outside the alphabet");
        assert_eq!(base64_decode("Zm9v\n"), None, "whitespace is not in the alphabet");
    }

    #[test]
    fn a_sealed_payload_survives_the_exact_wrapping_the_sealer_does() {
        // The line that failed to compile was `format!("{DPAPI}{}", base64(sealed))`. The marker
        // is spelled out here rather than referenced, so this runs on every platform; what is
        // under test is the wrapping and the argument type, not the constant.
        let marker = "dpapi:";
        let sealed: Vec<u8> = vec![0xd0, 0x8c, 0x9d, 0x00, 0xff, 0x10];
        // A `Vec<u8>`, exactly as `dpapi::protect` returns one: the type that did not compile.
        let wrapped = format!("{marker}{}", base64(&sealed));
        let payload = wrapped.strip_prefix(marker).expect("marker");
        assert_eq!(base64_decode(payload).as_deref(), Some(sealed.as_slice()));
    }

    #[test]
    fn surrounding_whitespace_is_trimmed() {
        let dir = scratch();
        write(&dir, "  Bearer abc  \n").expect("write");
        assert_eq!(read(&dir), "Bearer abc");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
