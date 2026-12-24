//! Where NewsRO keeps its files. The installed app uses the user's AppData; the portable build
//! (feature `portable`) keeps everything in `NewsRO-Date`, next to NewsRO.exe, and nowhere else.

use std::path::PathBuf;

pub const PORTABLE: bool = cfg!(feature = "portable");
const FOLDER: &str = "NewsRO-Date";

pub struct Places {
    /// Database and settings.
    pub data: PathBuf,
    /// Thumbnails.
    pub cache: PathBuf,
    /// The WebView2 profile (`EBWebView` is created inside).
    pub web: PathBuf,
}

/// The portable folder, created and proven writable.
fn portable() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let dir = exe.parent().ok_or("NewsRO.exe has no folder")?.join(FOLDER);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}\n{e}", dir.display()))?;
    let probe = dir.join(".scriere");
    std::fs::write(&probe, b"").and_then(|()| std::fs::remove_file(&probe)).map_err(|e| format!("{}\n{e}", dir.display()))?;
    Ok(dir)
}

pub fn places(app: &tauri::AppHandle) -> Result<Places, Box<dyn std::error::Error>> {
    use tauri::Manager;
    if PORTABLE {
        let dir = portable()?;
        return Ok(Places { cache: dir.join("cache"), web: dir.join("web"), data: dir });
    }
    let path = app.path();
    Ok(Places { data: path.app_data_dir()?, cache: path.app_cache_dir()?, web: path.app_local_data_dir()? })
}

/// Checks what the portable app needs before any window exists, and says plainly what is missing.
/// Returns false when NewsRO cannot run.
pub fn ready() -> bool {
    if !PORTABLE {
        return true;
    }
    if let Err(e) = portable() {
        tell(&format!("NewsRO nu poate scrie în folderul în care se află.\n\nMută tot folderul într-un loc unde ai voie să salvezi fișiere (de exemplu Documente) și pornește din nou NewsRO.exe.\n\n{e}"));
        return false;
    }
    if tauri::webview_version().is_err() {
        tell("Pe acest calculator lipsește Microsoft Edge WebView2 Runtime, componenta Windows cu care NewsRO își afișează fereastra.\n\nÎn mod normal vine cu Windows 11 și cu Microsoft 365. Cere departamentului IT să o instaleze.");
        return false;
    }
    true
}

#[cfg(windows)]
fn tell(text: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONWARNING, MB_OK};
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (text, title) = (wide(text), wide("NewsRO"));
    // SAFETY: both pointers are NUL-terminated UTF-16 buffers that outlive the call.
    unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), MB_OK | MB_ICONWARNING) };
}

#[cfg(not(windows))]
fn tell(text: &str) {
    eprintln!("{text}");
}
