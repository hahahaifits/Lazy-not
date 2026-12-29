//! The notification-area icon and the message-only window that receives its clicks.
//!
//! The icon is added once, from the UI thread, and removed when [`Tray`] drops (PLAN M5.1 R2). Its
//! window procedure does exactly two things: it sets the "wake requested" flag and asks egui for a
//! repaint. Every window action happens in `logic` (R2a, R4), so no data is touched from a message.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::OnceLock;

use eframe::egui;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_SETVERSION,
    NOTIFYICONDATAW, NOTIFYICONDATAW_0, NOTIFYICON_VERSION_4, NOTIFY_ICON_DATA_FLAGS,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconFromResourceEx, CreateWindowExW, DefWindowProcW, DestroyIcon, DestroyWindow,
    GetSystemMetrics, RegisterClassW, RegisterWindowMessageW, HICON, HWND_MESSAGE, LR_DEFAULTCOLOR,
    SM_CXSMICON, WINDOW_EX_STYLE, WINDOW_STYLE, WM_LBUTTONDBLCLK, WM_LBUTTONUP, WNDCLASSW,
};

/// The embedded ICO: 16 px and 32 px images of one vendored Solar icon (R8).
const ICON_BYTES: &[u8] = include_bytes!("../../../assets/icons/tray/target-harian.ico");
/// The icon's id inside its window.
const TRAY_ID: u32 = 1;
/// The tooltip text.
const TRAY_TIP: &str = "Target Harian";
/// The version `CreateIconFromResourceEx` expects: 3.0.
const ICON_VERSION: u32 = 0x0003_0000;
/// The window class of the message-only window.
const CLASS_NAME: &str = "TargetHarianTrayWindow";
/// The registered message that names the tray callback.
const CALLBACK_NAME: &str = "TargetHarianTrayCallback";
/// The size to fall back to when the shell metric is unavailable.
const FALLBACK_ICON_SIZE: u32 = 32;

/// Set by the message handler, cleared by `logic` (R2a, R4).
static WAKE: AtomicBool = AtomicBool::new(false);
/// The registered callback message; `0` until `install` succeeds.
static CALLBACK: AtomicU32 = AtomicU32::new(0);
/// The context the handler repaints; set once at install time.
static WAKE_CTX: OnceLock<egui::Context> = OnceLock::new();

/// The installed icon; dropping it removes the icon, the window, and the icon handle.
#[derive(Debug)]
pub struct Tray {
    hwnd: HWND,
    hicon: HICON,
}

impl Drop for Tray {
    fn drop(&mut self) {
        let data = notify_data(self.hwnd, self.hicon, CALLBACK.load(Ordering::Relaxed));
        // SAFETY: the icon was added by `install` and is removed exactly once here, so no ghost
        // icon is left behind (R2). Both handles were created by `install`.
        unsafe {
            let _ = Shell_NotifyIconW(NIM_DELETE, &data);
            let _ = DestroyIcon(self.hicon);
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

/// Adds the icon once and keeps it until the returned value drops.
pub fn install(ctx: &egui::Context) -> Result<Tray, String> {
    let _ = WAKE_CTX.set(ctx.clone());
    let callback = register_callback()?;
    CALLBACK.store(callback, Ordering::Relaxed);
    let instance = module_handle()?;
    let class = register_class(instance)?;
    let hwnd = create_window(instance, &class)?;
    let hicon = match load_icon() {
        Ok(hicon) => hicon,
        Err(message) => {
            // SAFETY: the window was created just above and no `Tray` exists yet, so its `Drop`
            // would never destroy it (R-2); the handle is not used again after this failure.
            unsafe {
                let _ = DestroyWindow(hwnd);
            }
            return Err(message);
        }
    };
    let data = notify_data(hwnd, hicon, callback);
    // SAFETY: `data` is a fully initialised `NOTIFYICONDATAW` whose `cbSize` field is set.
    let added = unsafe { Shell_NotifyIconW(NIM_ADD, &data) };
    if !added.as_bool() {
        // SAFETY: both handles were created above and are not used again after this failure.
        unsafe {
            let _ = DestroyIcon(hicon);
            let _ = DestroyWindow(hwnd);
        }
        return Err("ikon tray tidak dapat dipasang".to_string());
    }
    // Version 4 makes the callback carry the mouse message in the low word of `lparam`.
    let mut versioned = data;
    versioned.uFlags = NOTIFY_ICON_DATA_FLAGS(0);
    versioned.Anonymous = NOTIFYICONDATAW_0 {
        uVersion: NOTIFYICON_VERSION_4,
    };
    // SAFETY: `versioned` is a copy of the fully initialised `data` with exactly two fields
    // changed: `uFlags` is zeroed because `NIM_SETVERSION` requires it, and `Anonymous.uVersion`
    // is set to version 4. `cbSize`, `hWnd`, and `uID` still name the icon already added, and the
    // struct stays a plain `NOTIFYICONDATAW` whose layout does not depend on those two values.
    let accepted = unsafe { Shell_NotifyIconW(NIM_SETVERSION, &versioned) };
    if !accepted.as_bool() {
        // Version 4 is what puts the mouse message in `lparam`, so a silent failure would weaken
        // the click path without a word: the icon goes down like a failed add (R-5).
        // SAFETY: the icon was added above and is removed exactly once here; both handles came
        // from this function and are not used again after this failure.
        unsafe {
            let _ = Shell_NotifyIconW(NIM_DELETE, &data);
            let _ = DestroyIcon(hicon);
            let _ = DestroyWindow(hwnd);
        }
        return Err("ikon tray tidak dapat memakai versi 4".to_string());
    }
    Ok(Tray { hwnd, hicon })
}

/// Marks "wake requested" and asks for a repaint: the whole job of the message handler (R2a).
pub fn request_wake() {
    WAKE.store(true, Ordering::SeqCst);
    if let Some(ctx) = WAKE_CTX.get() {
        ctx.request_repaint();
    }
}

/// Takes the pending wake request, if any (R4).
pub fn take_wake() -> bool {
    WAKE.swap(false, Ordering::SeqCst)
}

/// The widths of every image in an ICO file, in file order (R9e).
pub fn ico_sizes(bytes: &[u8]) -> Result<Vec<u32>, String> {
    let count = ico_count(bytes)?;
    let mut sizes = Vec::with_capacity(count);
    for index in 0..count {
        sizes.push(ico_entry(bytes, index)?.width as u32);
    }
    Ok(sizes)
}

/// The message-only window's procedure: a tray click only sets the flag and asks for a repaint.
unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let callback = CALLBACK.load(Ordering::Relaxed);
    if callback != 0 && message == callback {
        // Version 4 packs the mouse message into the low word of `lparam`.
        let event = (lparam.0 as u32) & 0xffff;
        if event == WM_LBUTTONUP || event == WM_LBUTTONDBLCLK {
            request_wake();
        }
        return LRESULT(0);
    }
    // SAFETY: every message this window does not handle goes to the default procedure.
    unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
}

/// Registers the callback message name and returns its id.
fn register_callback() -> Result<u32, String> {
    let name = wide(CALLBACK_NAME);
    // SAFETY: the name is NUL-terminated and outlives the call.
    let message = unsafe { RegisterWindowMessageW(PCWSTR(name.as_ptr())) };
    if message == 0 {
        return Err("pesan tray tidak dapat didaftarkan".to_string());
    }
    Ok(message)
}

/// This process's own module handle, as the window's instance.
fn module_handle() -> Result<HINSTANCE, String> {
    // SAFETY: a null module name asks for the module of this process.
    let module = unsafe { GetModuleHandleW(None) }
        .map_err(|error| format!("modul aplikasi tidak ditemukan: {error}"))?;
    Ok(HINSTANCE(module.0))
}

/// Registers the window class and returns its NUL-terminated name.
fn register_class(instance: HINSTANCE) -> Result<Vec<u16>, String> {
    let name = wide(CLASS_NAME);
    let class = WNDCLASSW {
        hInstance: instance,
        lpfnWndProc: Some(window_proc),
        lpszClassName: PCWSTR(name.as_ptr()),
        ..Default::default()
    };
    // SAFETY: `class` points at a NUL-terminated class name that outlives the call.
    let atom = unsafe { RegisterClassW(&class) };
    if atom == 0 {
        return Err("kelas window tray tidak dapat didaftarkan".to_string());
    }
    Ok(name)
}

/// Creates the message-only window that receives the tray callback.
fn create_window(instance: HINSTANCE, class: &[u16]) -> Result<HWND, String> {
    // SAFETY: the class name is NUL-terminated and registered; `HWND_MESSAGE` makes a window that
    // never shows up on screen.
    unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            PCWSTR(class.as_ptr()),
            PCWSTR(class.as_ptr()),
            WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            Some(HWND_MESSAGE),
            None,
            Some(instance),
            None,
        )
    }
    .map_err(|error| format!("window tray tidak dapat dibuat: {error}"))
}

/// Loads the embedded image closest to the shell's small-icon size.
fn load_icon() -> Result<HICON, String> {
    let size = small_icon_size();
    let image = ico_image(ICON_BYTES, size)?;
    // SAFETY: `image` is one icon image (header plus masks) taken from the embedded ICO.
    unsafe {
        CreateIconFromResourceEx(
            image,
            true,
            ICON_VERSION,
            size as i32,
            size as i32,
            LR_DEFAULTCOLOR,
        )
    }
    .map_err(|error| format!("ikon tray tidak dapat dimuat: {error}"))
}

/// The small-icon size the shell asks for; 32 px when the metric is unavailable (A-ICO).
fn small_icon_size() -> u32 {
    // SAFETY: `SM_CXSMICON` is a plain metric query with no pointer arguments.
    let size = unsafe { GetSystemMetrics(SM_CXSMICON) };
    if size > 0 {
        size as u32
    } else {
        FALLBACK_ICON_SIZE
    }
}

/// The `NOTIFYICONDATAW` that adds or removes the icon.
fn notify_data(hwnd: HWND, hicon: HICON, callback: u32) -> NOTIFYICONDATAW {
    let mut data = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ID,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        uCallbackMessage: callback,
        hIcon: hicon,
        ..Default::default()
    };
    let tip: Vec<u16> = TRAY_TIP.encode_utf16().take(data.szTip.len() - 1).collect();
    data.szTip[..tip.len()].copy_from_slice(&tip);
    data
}

/// One image of an ICO file.
struct IcoEntry<'a> {
    width: u8,
    data: &'a [u8],
}

/// The image closest to `wanted` pixels, as the bytes `CreateIconFromResourceEx` expects.
fn ico_image(bytes: &[u8], wanted: u32) -> Result<&[u8], String> {
    let count = ico_count(bytes)?;
    let mut best: Option<(u32, &[u8])> = None;
    for index in 0..count {
        let entry = ico_entry(bytes, index)?;
        let distance = (entry.width as u32).abs_diff(wanted);
        if best.is_none_or(|(best_distance, _)| distance < best_distance) {
            best = Some((distance, entry.data));
        }
    }
    match best {
        Some((_, data)) => Ok(data),
        None => Err("berkas ikon tray tidak memuat gambar".to_string()),
    }
}

/// How many images the ICO directory names.
fn ico_count(bytes: &[u8]) -> Result<usize, String> {
    if bytes.len() < 6 {
        return Err("berkas ikon tray terlalu pendek".to_string());
    }
    let kind = read_u16(bytes, 2)?;
    if kind != 1 {
        return Err("berkas ikon tray bukan ICO".to_string());
    }
    Ok(read_u16(bytes, 4)? as usize)
}

/// One directory entry, with its image bytes.
fn ico_entry(bytes: &[u8], index: usize) -> Result<IcoEntry<'_>, String> {
    let start = 6 + index * 16;
    if bytes.len() < start + 16 {
        return Err("entri ikon tray terpotong".to_string());
    }
    let width = bytes[start];
    let size = read_u32(bytes, start + 8)? as usize;
    let offset = read_u32(bytes, start + 12)? as usize;
    let end = offset
        .checked_add(size)
        .ok_or_else(|| "entri ikon tray terlalu besar".to_string())?;
    if end > bytes.len() {
        return Err("gambar ikon tray terpotong".to_string());
    }
    Ok(IcoEntry {
        width,
        data: &bytes[offset..end],
    })
}

fn read_u16(bytes: &[u8], at: usize) -> Result<u16, String> {
    let pair = bytes
        .get(at..at + 2)
        .ok_or_else(|| "berkas ikon tray terlalu pendek".to_string())?;
    Ok(u16::from_le_bytes([pair[0], pair[1]]))
}

fn read_u32(bytes: &[u8], at: usize) -> Result<u32, String> {
    let quad = bytes
        .get(at..at + 4)
        .ok_or_else(|| "berkas ikon tray terlalu pendek".to_string())?;
    Ok(u32::from_le_bytes([quad[0], quad[1], quad[2], quad[3]]))
}

/// A NUL-terminated UTF-16 copy of `text`.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}
