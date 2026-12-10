//! Panic hook: write a crash log and, on Windows, show a message box instead of vanishing silently.
use std::path::{Path, PathBuf};

pub fn install(log: Option<PathBuf>) {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Some(path) = &log {
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
                use std::io::Write;
                let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
                let _ = write!(f, "=== panic at unix time {secs} ===\n{info}\n{}\n", std::backtrace::Backtrace::force_capture());
            }
        }
        prev(info);
        if cfg!(windows) && std::thread::current().name() == Some("main") {
            show_error_box(&crash_message(log.as_deref()));
        }
    }));
}

pub fn crash_message(log: Option<&Path>) -> String {
    let path = log.map_or("(no log file)".to_string(), |p| p.display().to_string());
    format!(
        "BioNet ran into a problem and has to close.\n\nBioNet saves your network every 10 seconds, so your last copy will be offered when you start it again.\n\nDetails were written to:\n{path}"
    )
}

#[cfg(windows)]
#[allow(unsafe_code)]
pub fn show_error_box(text: &str) {
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(hwnd: *mut core::ffi::c_void, text: *const u16, caption: *const u16, utype: u32) -> i32;
    }
    let w = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let (t, c) = (w(text), w("BioNet"));
    // SAFETY: both buffers are NUL-terminated UTF-16 and outlive the call.
    unsafe {
        MessageBoxW(std::ptr::null_mut(), t.as_ptr(), c.as_ptr(), 0x10 /* MB_ICONERROR | MB_OK */);
    }
}

#[cfg(not(windows))]
pub fn show_error_box(text: &str) {
    eprintln!("{text}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn message_mentions_path() {
        let m = crash_message(Some(Path::new("/x/crash.log")));
        assert!(m.contains("/x/crash.log") && m.starts_with("BioNet ran into a problem"));
        assert!(crash_message(None).contains("(no log file)"));
    }

    #[test]
    fn log_written_on_panic() {
        let dir = std::env::temp_dir().join(format!("bionet-learn-test-{}-crash", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("crash.log");
        install(Some(path.clone()));
        let r = std::thread::Builder::new().name("worker".into()).spawn(|| panic!("boom-test")).unwrap().join();
        assert!(r.is_err());
        let _ = std::panic::take_hook();
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        assert!(text.contains("boom-test"), "{text}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
