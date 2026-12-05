//! Windows start-up safety net.
//!
//! Some PCs (virtual machines, remote desktops, very old or missing graphics
//! drivers) only offer Windows' built-in OpenGL 1.1, which can't open the game
//! window. The Windows download ships Mesa's software OpenGL renderer in a
//! `mesa` folder next to the exe. The game starts normally first; if the window
//! never comes up, it starts itself again using the bundled renderer. If that
//! fails too, a message box explains what happened instead of closing silently.

use std::ffi::c_void;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

/// Set by the game once its first frame has been drawn.
pub static WINDOW_UP: AtomicBool = AtomicBool::new(false);

const CHILD_ENV: &str = "NUBBY_SOFTWARE_GL";

#[link(name = "kernel32")]
extern "system" {
    fn SetDllDirectoryW(path: *const u16) -> i32;
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetModuleFileNameW(module: *mut c_void, buf: *mut u16, len: u32) -> u32;
}
#[link(name = "user32")]
extern "system" {
    fn MessageBoxW(hwnd: *mut c_void, text: *const u16, caption: *const u16, flags: u32) -> i32;
}

fn wide(s: &std::ffi::OsStr) -> Vec<u16> {
    s.encode_wide().chain(std::iter::once(0)).collect()
}

fn mesa_dir() -> Option<PathBuf> {
    let d = std::env::current_exe().ok()?.parent()?.join("mesa");
    d.join("opengl32.dll").is_file().then_some(d)
}

/// Show an error box (MB_ICONERROR) and quit.
fn fail(text: &str) -> ! {
    let t = wide(std::ffi::OsStr::new(text));
    let c = wide(std::ffi::OsStr::new("Nubby Nibbles"));
    unsafe {
        MessageBoxW(std::ptr::null_mut(), t.as_ptr(), c.as_ptr(), 0x10);
    }
    std::process::exit(1);
}

/// Load the bundled software renderer so the window code picks it up instead
/// of Windows' own OpenGL. Returns false if it couldn't be loaded.
fn use_software_gl(dir: &PathBuf) -> bool {
    std::env::set_var("GALLIUM_DRIVER", "llvmpipe");
    let d = wide(dir.as_os_str());
    let name = wide(std::ffi::OsStr::new("opengl32.dll"));
    unsafe {
        if SetDllDirectoryW(d.as_ptr()) == 0 {
            return false;
        }
        let m = LoadLibraryW(name.as_ptr());
        if m.is_null() {
            return false;
        }
        let mut buf = [0u16; 1024];
        let n = GetModuleFileNameW(m, buf.as_mut_ptr(), buf.len() as u32) as usize;
        let path = String::from_utf16_lossy(&buf[..n]).to_lowercase();
        path.contains("\\mesa\\")
    }
}

/// Call before the game window is created.
pub fn prepare() {
    let child = std::env::var_os(CHILD_ENV).is_some();
    if child {
        match mesa_dir() {
            Some(d) if use_software_gl(&d) => {}
            _ => fail("Nubby Nibbles couldn't load its built-in graphics renderer (the \"mesa\" folder).\n\nPlease unzip the whole NubbyNibbles folder and run NubbyNibbles.exe from there."),
        }
    }
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        default_hook(info);
        let msg = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_default();
        if WINDOW_UP.load(Ordering::SeqCst) {
            fail(&format!("Nubby Nibbles hit a problem and has to close.\n\n{msg}"));
        }
        if child {
            fail(&format!(
                "Nubby Nibbles couldn't open its window, even with its built-in software renderer.\n\n{msg}"
            ));
        }
        if mesa_dir().is_none() {
            fail(&format!(
                "Nubby Nibbles couldn't open its window. This PC's graphics driver doesn't offer the OpenGL the game needs, and the built-in fallback (the \"mesa\" folder) is missing.\n\nPlease unzip the whole NubbyNibbles folder and run NubbyNibbles.exe from there, or update your graphics driver.\n\n{msg}"
            ));
        }
        // the window never came up: try again with the bundled software renderer
        let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("NubbyNibbles.exe"));
        match std::process::Command::new(exe).args(std::env::args_os().skip(1)).env(CHILD_ENV, "1").status() {
            Ok(st) => std::process::exit(st.code().unwrap_or(0)),
            Err(e) => fail(&format!("Nubby Nibbles couldn't restart with its built-in renderer.\n\n{e}")),
        }
    }));
}
