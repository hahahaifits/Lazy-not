//! "Run at Windows sign-in", stored only in the registry.
//!
//! The value lives in `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` as `REG_SZ` holding the
//! quoted executable path. The registry is the single source of truth: no `setting` row mirrors it
//! (PLAN M5.1 R7, A-AUTOSTART-TRUTH).

use std::path::Path;

use windows::core::PCWSTR;
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR};
use windows::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_SAM_FLAGS, REG_SZ,
};

/// The `Run` key of the current user.
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// The value name the real app writes; a test must use another name (R9c).
pub const VALUE_NAME: &str = "TargetHarian";

/// An open registry key, closed when it drops.
struct Key(HKEY);

impl Drop for Key {
    fn drop(&mut self) {
        // SAFETY: the handle came from `RegOpenKeyExW` and is closed exactly once, here.
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}

/// Whether `name` is present under the `Run` key.
pub fn is_enabled(name: &str) -> Result<bool, String> {
    Ok(value(name)?.is_some())
}

/// The stored data of `name`, or `None` when the value is absent.
pub fn value(name: &str) -> Result<Option<String>, String> {
    let key = open(KEY_QUERY_VALUE)?;
    let value_name = wide(name);
    let mut kind = REG_SZ;
    let mut size = 0u32;
    // SAFETY: `key` is open; the name is NUL-terminated and outlives the call; a null data pointer
    // with a size pointer asks only for the byte size of the value.
    let status = unsafe {
        RegQueryValueExW(
            key.0,
            PCWSTR(value_name.as_ptr()),
            None,
            Some(&mut kind),
            None,
            Some(&mut size),
        )
    };
    match status {
        ERROR_SUCCESS => {}
        ERROR_FILE_NOT_FOUND => return Ok(None),
        other => return Err(format!("autostart tidak dapat dibaca: {}", describe(other))),
    }
    if size == 0 {
        return Ok(Some(String::new()));
    }

    let mut buffer = vec![0u8; size as usize];
    // SAFETY: the buffer holds `size` bytes and the size pointer states exactly that.
    let status = unsafe {
        RegQueryValueExW(
            key.0,
            PCWSTR(value_name.as_ptr()),
            None,
            Some(&mut kind),
            Some(buffer.as_mut_ptr()),
            Some(&mut size),
        )
    };
    if status != ERROR_SUCCESS {
        return Err(format!(
            "autostart tidak dapat dibaca: {}",
            describe(status)
        ));
    }
    let units: Vec<u16> = buffer
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes(*pair))
        .collect();
    Ok(Some(
        String::from_utf16_lossy(&units)
            .trim_end_matches('\0')
            .to_string(),
    ))
}

/// Writes `name` with the quoted `exe` path, replacing an earlier value.
pub fn set_enabled(name: &str, exe: &Path) -> Result<(), String> {
    let key = open(KEY_SET_VALUE)?;
    let value_name = wide(name);
    let quoted = format!("\"{}\"", exe.display());
    let data = utf16_bytes(&quoted);
    // SAFETY: `key` is open for writing; the name is NUL-terminated; the data slice is a valid
    // `REG_SZ` byte buffer that outlives the call.
    let status = unsafe {
        RegSetValueExW(
            key.0,
            PCWSTR(value_name.as_ptr()),
            None,
            REG_SZ,
            Some(&data),
        )
    };
    if status == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(format!(
            "autostart tidak dapat dinyalakan: {}",
            describe(status)
        ))
    }
}

/// Removes `name`; a value that is already absent counts as success.
pub fn disable(name: &str) -> Result<(), String> {
    let key = open(KEY_SET_VALUE)?;
    let value_name = wide(name);
    // SAFETY: `key` is open for writing and the name is NUL-terminated.
    let status = unsafe { RegDeleteValueW(key.0, PCWSTR(value_name.as_ptr())) };
    match status {
        ERROR_SUCCESS | ERROR_FILE_NOT_FOUND => Ok(()),
        other => Err(format!(
            "autostart tidak dapat dimatikan: {}",
            describe(other)
        )),
    }
}

/// Opens the `Run` key with `access`.
fn open(access: REG_SAM_FLAGS) -> Result<Key, String> {
    let path = wide(RUN_KEY);
    let mut key = HKEY(std::ptr::null_mut());
    // SAFETY: the subkey is NUL-terminated and outlives the call; `key` is a valid out pointer.
    let status = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(path.as_ptr()),
            None,
            access,
            &mut key,
        )
    };
    if status == ERROR_SUCCESS {
        Ok(Key(key))
    } else {
        Err(format!(
            "kunci autostart tidak dapat dibuka: {}",
            describe(status)
        ))
    }
}

/// A NUL-terminated UTF-16 copy of `text`.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// The little-endian bytes of a NUL-terminated UTF-16 string, as `REG_SZ` stores it.
fn utf16_bytes(text: &str) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(text.len() * 2 + 2);
    for unit in wide(text) {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    bytes
}

/// One Indonesian sentence for a Windows error code.
fn describe(status: WIN32_ERROR) -> String {
    format!("galat Windows {}", status.0)
}
