// Linux: the ALSA sound library is often installed without its development
// symlink (libasound.so). Point the linker at the runtime library instead so
// the game builds without extra system packages.
fn main() {
    #[cfg(target_os = "linux")]
    {
        let out = std::env::var("OUT_DIR").unwrap();
        let candidates = [
            "/usr/lib64/libasound.so.2",
            "/usr/lib/x86_64-linux-gnu/libasound.so.2",
            "/usr/lib/aarch64-linux-gnu/libasound.so.2",
            "/usr/lib/libasound.so.2",
        ];
        let have_dev = ["/usr/lib64/libasound.so", "/usr/lib/x86_64-linux-gnu/libasound.so", "/usr/lib/libasound.so"]
            .iter()
            .any(|p| std::path::Path::new(p).exists());
        if !have_dev {
            if let Some(src) = candidates.iter().find(|p| std::path::Path::new(p).exists()) {
                let link = std::path::Path::new(&out).join("libasound.so");
                let _ = std::fs::remove_file(&link);
                let _ = std::os::unix::fs::symlink(src, &link);
                println!("cargo:rustc-link-search=native={}", out);
            }
        }
    }
    // Windows: put the app icon and version details into the .exe
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("packaging/icons/nubby-nibbles.ico");
        res.set("ProductName", "Nubby Nibbles");
        res.set("FileDescription", "Nubby Nibbles");
        if let Err(e) = res.compile() {
            println!("cargo:warning=could not embed the Windows icon: {}", e);
        }
    }
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=packaging/icons/nubby-nibbles.ico");
}
