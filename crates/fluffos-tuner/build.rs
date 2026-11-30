//! * embeds every `assets/mascot/<pose>.png` the artist dropped in;
//! * on Windows targets, embeds the app icon, version info and a manifest
//!   that requests administrator rights and per-monitor DPI awareness.

use std::fmt::Write as _;
use std::path::PathBuf;

const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity type="win32" name="FluffOS.Tuner" version="1.0.0.0"/>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="{LEVEL}" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
    </application>
  </compatibility>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
      <longPathAware xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">true</longPathAware>
    </windowsSettings>
  </application>
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0"
        processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
    </dependentAssembly>
  </dependency>
</assembly>
"#;

fn main() {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let assets = manifest_dir.join("../../assets");
    let mascot = assets.join("mascot");
    println!("cargo:rerun-if-changed={}", mascot.display());

    let mut code = String::from(
        "/// Mascot art embedded at build time: (pose, png bytes).\npub static EMBEDDED_MASCOT: &[(&str, &[u8])] = &[\n",
    );
    if let Ok(entries) = std::fs::read_dir(&mascot) {
        let mut files: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")))
            .collect();
        files.sort();
        for f in files {
            let stem = f.file_stem().unwrap().to_string_lossy().to_lowercase();
            let abs = f.canonicalize().unwrap();
            println!("cargo:rerun-if-changed={}", abs.display());
            writeln!(code, "    ({stem:?}, include_bytes!({:?})),", abs.display().to_string()).unwrap();
        }
    }
    code.push_str("];\n");
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("mascot_assets.rs");
    std::fs::write(out, code).unwrap();

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let icon = assets.join("app.ico");
        println!("cargo:rerun-if-changed={}", icon.display());
        // release builds ask for admin rights (UAC); debug builds run as the
        // current user so `cargo run -- --demo` works from any terminal
        let level = if std::env::var("PROFILE").as_deref() == Ok("release") {
            "requireAdministrator"
        } else {
            "asInvoker"
        };
        let manifest = MANIFEST.replace("{LEVEL}", level);
        let mut res = winresource::WindowsResource::new();
        if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu") {
            // cross-compiling from Linux with mingw-w64
            if let Ok(prefix) = std::env::var("FLUFF_MINGW_PREFIX") {
                res.set_toolkit_path(&prefix);
            }
            res.set_windres_path("x86_64-w64-mingw32-windres");
            res.set_ar_path("x86_64-w64-mingw32-ar");
        }
        res.set_icon(icon.to_str().unwrap())
            .set("ProductName", "FluffOS Tuner")
            .set("FileDescription", "FluffOS Tuner — Windows 11 tweaker")
            .set("CompanyName", "FluffOS")
            .set("LegalCopyright", "MIT License")
            .set_manifest(&manifest);
        if let Err(e) = res.compile() {
            println!("cargo:warning=could not embed Windows resources: {e}");
        }
    }
}
