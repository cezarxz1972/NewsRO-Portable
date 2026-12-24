//! Where NewsRO keeps its files. The installed app uses the user's AppData; the portable build
//! (feature `portable`) keeps everything in `NewsRO-Date`, next to NewsRO.exe, and nowhere else.

use std::path::{Path, PathBuf};

pub const PORTABLE: bool = cfg!(feature = "portable");
const FOLDER: &str = "NewsRO-Date";

pub struct Places {
    /// Database and settings.
    pub data: PathBuf,
    /// Thumbnails.
    pub cache: PathBuf,
    /// The WebView2 profile (`EBWebView` is created inside).
    pub web: PathBuf,
    /// Temporary files of SQLite and WebView2. None: the account's own Temp folder.
    pub temp: Option<PathBuf>,
}

/// The portable layout: every path is inside `dir`.
fn inside(dir: PathBuf) -> Places {
    Places { cache: dir.join("cache"), web: dir.join("web"), temp: Some(dir.join("temp")), data: dir }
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
        return Ok(inside(portable()?));
    }
    let path = app.path();
    Ok(Places { data: path.app_data_dir()?, cache: path.app_cache_dir()?, web: path.app_local_data_dir()?, temp: None })
}

/// Empties the portable folder's own Temp and gives it to SQLite. Runs before the database opens
/// and only in the first copy of NewsRO, so nothing in there is in use.
pub fn prepare_temp(places: &Places) -> Result<(), String> {
    let Some(temp) = &places.temp else { return Ok(()) };
    let _ = std::fs::remove_dir_all(temp);
    std::fs::create_dir_all(temp).map_err(|e| format!("{}\n{e}", temp.display()))?;
    newsro_core::tempdir::set_sqlite_temp_dir(temp).map_err(|e| e.to_string())
}

/// Runs `open` with the portable Temp folder in the environment. WebView2 starts its processes
/// while a window opens and they keep the environment they started with. It is put back
/// afterwards, so a browser opened from a link does not inherit NewsRO's folder.
pub fn with_temp<T>(temp: Option<&Path>, open: impl FnOnce() -> T) -> T {
    let Some(temp) = temp else { return open() };
    let before = ["TEMP", "TMP"].map(|name| (name, std::env::var_os(name)));
    for (name, _) in &before {
        std::env::set_var(name, temp);
    }
    let result = open();
    for (name, value) in before {
        match value {
            Some(value) => std::env::set_var(name, value),
            None => std::env::remove_var(name),
        }
    }
    result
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_portable_layout_never_leaves_its_folder() {
        let dir = PathBuf::from("stick").join(FOLDER);
        let p = inside(dir.clone());
        for path in [&p.data, &p.cache, &p.web, p.temp.as_ref().unwrap()] {
            assert!(path.starts_with(&dir), "{}", path.display());
        }
        assert!(portable().unwrap().starts_with(std::env::current_exe().unwrap().parent().unwrap()));
    }

    #[test]
    fn the_portable_temp_is_used_only_while_a_window_opens() {
        let before = std::env::var_os("TEMP");
        let dir = PathBuf::from("NewsRO-Date").join("temp");
        let seen = with_temp(Some(&dir), || (std::env::var_os("TEMP"), std::env::var_os("TMP")));
        assert_eq!(seen, (Some(dir.clone().into_os_string()), Some(dir.into_os_string())));
        assert_eq!(std::env::var_os("TEMP"), before);
    }

    /// New code must ask `Places` for a folder instead of picking one of the account's.
    #[test]
    fn no_other_file_picks_its_own_folder() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        for dir in [root.join("src"), root.join("../crates/newsro-core/src")] {
            for file in std::fs::read_dir(dir).unwrap().flatten().map(|f| f.path()) {
                let name = file.file_name().unwrap().to_string_lossy().into_owned();
                if name == "place.rs" || !name.ends_with(".rs") {
                    continue;
                }
                let text = std::fs::read_to_string(&file).unwrap();
                let code = text.split("#[cfg(test)]").next().unwrap();
                for word in ["temp_dir()", "app_data_dir", "app_cache_dir", "app_local_data_dir", "app_log_dir", "LOCALAPPDATA\"", "\"APPDATA", "\"TEMP\"", "RegSetKeyValueW("] {
                    // The installed app's notifications, not compiled into the portable one.
                    let allowed = name == "alerts.rs" && word == "RegSetKeyValueW(";
                    assert!(allowed || !code.contains(word), "{name} uses {word}");
                }
            }
        }
    }
}
