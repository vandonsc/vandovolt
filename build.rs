use std::{env, fs, path::PathBuf, process::Command};

fn resource_compiler() -> PathBuf {
    let root = PathBuf::from(
        env::var_os("ProgramFiles(x86)").unwrap_or_else(|| r"C:\Program Files (x86)".into()),
    )
    .join(r"Windows Kits\10\bin");
    let architecture = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("x86_64") => "x64",
        Ok("aarch64") => "arm64",
        _ => "x86",
    };
    let mut candidates: Vec<_> = fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path().join(architecture).join("rc.exe"))
        .filter(|path| path.is_file())
        .collect();
    candidates.sort();
    candidates.pop().unwrap_or_else(|| PathBuf::from("rc.exe"))
}

fn main() {
    println!("cargo:rerun-if-changed=assets/branding/vandovolt.ico");
    println!("cargo:rerun-if-changed=Cargo.toml");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let version = env::var("CARGO_PKG_VERSION").expect("package version");
    let numeric_version = version.split(['-', '+']).next().unwrap_or("0.0.0");
    let mut parts = numeric_version
        .split('.')
        .map(|part| part.parse::<u16>().unwrap_or(0));
    let numbers = (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        0,
    );
    let manifest_arch = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("x86_64") => "amd64",
        Ok("aarch64") => "arm64",
        _ => "x86",
    };
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest directory"));
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("output directory"));
    let icon = manifest.join("assets/branding/vandovolt.ico");
    let icon_resource_path = icon.to_string_lossy().replace('\\', "/");
    let resource = output.join("vandovolt.rc");
    let manifest_file = output.join("vandovolt.manifest");
    let manifest_resource_path = manifest_file.to_string_lossy().replace('\\', "/");
    let compiled = output.join("vandovolt.res");
    let manifest_xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity version="{}.{}.{}.{}" processorArchitecture="{}" name="vandonsc.VandoVolt" type="win32"/>
  <description>VandoVolt</description>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
    </windowsSettings>
  </application>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}}"/>
    </application>
  </compatibility>
</assembly>
"#,
        numbers.0, numbers.1, numbers.2, numbers.3, manifest_arch
    );
    fs::write(&manifest_file, manifest_xml).expect("write Windows application manifest");
    let contents = format!(
        r#"1 ICON "{}"
1 24 "{}"
1 VERSIONINFO
FILEVERSION {},{},{},{}
PRODUCTVERSION {},{},{},{}
FILEFLAGSMASK 0x3fL
FILEOS 0x40004L
FILETYPE 0x1L
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "Comments", "A lightweight, secure and open-source wireless peripheral battery monitor for Windows, built with Rust.\0"
      VALUE "CompanyName", "vandonsc\0"
      VALUE "FileDescription", "VandoVolt\0"
      VALUE "FileVersion", "{}\0"
      VALUE "InternalName", "VandoVolt\0"
      VALUE "OriginalFilename", "VandoVolt.exe\0"
      VALUE "ProductName", "VandoVolt\0"
      VALUE "ProductVersion", "{}\0"
      VALUE "LegalCopyright", "Copyright (c) vandonsc\0"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x0409, 1200
  END
END
"#,
        icon_resource_path,
        manifest_resource_path,
        numbers.0,
        numbers.1,
        numbers.2,
        numbers.3,
        numbers.0,
        numbers.1,
        numbers.2,
        numbers.3,
        version,
        version
    );
    fs::write(&resource, contents).expect("write Windows resource script");
    let status = Command::new(resource_compiler())
        .arg("/nologo")
        .arg(format!("/fo{}", compiled.display()))
        .arg(&resource)
        .status()
        .expect("run Windows resource compiler (rc.exe)");
    assert!(status.success(), "rc.exe failed");
    println!("cargo:rustc-link-arg-bin=VandoVolt={}", compiled.display());
}
