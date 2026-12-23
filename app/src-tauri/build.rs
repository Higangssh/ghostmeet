fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        // the Swift runtime for ScreenCaptureKit (see crates/meetbutler-audio/build.rs)
        println!("cargo:rustc-link-arg=-Wl,-rpath,/usr/lib/swift");
        link_clang_runtime();
    }
    tauri_build::build()
}

/// whisper.cpp's Metal code asks at run time which macOS it is on (`@available`). Built
/// for the bundle's minimum macOS (13), that calls `__isPlatformVersionAtLeast` from
/// clang's own runtime, which clang links by itself but not when rustc drives it.
fn link_clang_runtime() {
    let found = std::process::Command::new("clang")
        .arg("--print-file-name=libclang_rt.osx.a")
        .output()
        .ok()
        .and_then(|out| String::from_utf8(out.stdout).ok())
        .map(|path| path.trim().to_string());
    // not found, clang prints the bare name back
    match found {
        Some(path) if std::path::Path::new(&path).is_absolute() => {
            println!("cargo:rustc-link-arg={path}")
        }
        _ => println!("cargo:warning=clang's runtime was not found; the bundle may not link"),
    }
}
