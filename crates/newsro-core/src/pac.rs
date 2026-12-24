//! Company networks often name their proxy through a setup script (PAC). reqwest reads only a
//! fixed proxy from the Windows settings, so the script is evaluated by WinHTTP, the way Windows
//! programs do. Nothing changes when no script is configured.

use std::collections::HashMap;
use std::ptr::null;
use std::sync::Mutex;

use windows_sys::Win32::Foundation::GlobalFree;
use windows_sys::Win32::Networking::WinHttp::{
    WinHttpGetIEProxyConfigForCurrentUser, WinHttpGetProxyForUrl, WinHttpOpen, WINHTTP_ACCESS_TYPE_NAMED_PROXY,
    WINHTTP_ACCESS_TYPE_NO_PROXY, WINHTTP_AUTOPROXY_CONFIG_URL, WINHTTP_AUTOPROXY_OPTIONS,
    WINHTTP_CURRENT_USER_IE_PROXY_CONFIG, WINHTTP_PROXY_INFO,
};

/// Copies and frees a string that WinHTTP allocated.
///
/// # Safety
/// `p` must be null or a NUL-terminated string from WinHTTP that nobody else frees.
unsafe fn take(p: *mut u16) -> Option<String> {
    if p.is_null() {
        return None;
    }
    let len = (0..).take_while(|&i| *p.add(i) != 0).count();
    let text = String::from_utf16_lossy(std::slice::from_raw_parts(p, len));
    GlobalFree(p.cast());
    (!text.trim().is_empty()).then_some(text)
}

fn script_url() -> Option<String> {
    // SAFETY: the struct is plain data; WinHTTP fills it and hands over the strings.
    unsafe {
        let mut config: WINHTTP_CURRENT_USER_IE_PROXY_CONFIG = std::mem::zeroed();
        if WinHttpGetIEProxyConfigForCurrentUser(&mut config) == 0 {
            return None;
        }
        take(config.lpszProxy);
        take(config.lpszProxyBypass);
        take(config.lpszAutoConfigUrl)
    }
}

/// `PROXY a:8080; DIRECT` arrives from WinHTTP as `a:8080` (or a list): the first one is used.
fn first_proxy(list: &str) -> Option<url::Url> {
    let first = list.split([';', ' ']).map(str::trim).find(|s| !s.is_empty())?;
    let first = first.split_once('=').map_or(first, |(_, address)| address);
    let text = if first.contains("://") { first.to_string() } else { format!("http://{first}") };
    url::Url::parse(&text).ok()
}

/// The proxy rule from the user's setup script, if Windows has one.
pub fn proxy() -> Option<reqwest::Proxy> {
    let script: Vec<u16> = script_url()?.encode_utf16().chain([0]).collect();
    // SAFETY: no name or bypass list is passed; the session lives as long as the program.
    let session = unsafe { WinHttpOpen(null(), WINHTTP_ACCESS_TYPE_NO_PROXY, null(), null(), 0) } as usize;
    if session == 0 {
        return None;
    }
    let known: Mutex<HashMap<String, Option<url::Url>>> = Mutex::default();
    Some(reqwest::Proxy::custom(move |target| {
        let host = format!("{}://{}", target.scheme(), target.host_str()?);
        if let Some(answer) = known.lock().ok()?.get(&host) {
            return answer.clone();
        }
        let address: Vec<u16> = format!("{host}/").encode_utf16().chain([0]).collect();
        // SAFETY: every pointer refers to a buffer that outlives the call; results are freed by `take`.
        let answer = unsafe {
            let mut options: WINHTTP_AUTOPROXY_OPTIONS = std::mem::zeroed();
            options.dwFlags = WINHTTP_AUTOPROXY_CONFIG_URL;
            options.lpszAutoConfigUrl = script.as_ptr();
            let mut info: WINHTTP_PROXY_INFO = std::mem::zeroed();
            if WinHttpGetProxyForUrl(session as *mut _, address.as_ptr(), &mut options, &mut info) == 0 {
                return None; // the script could not be read now: ask again next time
            }
            take(info.lpszProxyBypass);
            let list = take(info.lpszProxy);
            (info.dwAccessType == WINHTTP_ACCESS_TYPE_NAMED_PROXY).then_some(list).flatten().and_then(|l| first_proxy(&l))
        };
        known.lock().ok()?.insert(host, answer.clone());
        answer
    }))
}
