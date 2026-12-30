fn version_commas(version: &str) -> String {
    let mut parts: Vec<&str> = version.split('.').collect();
    while parts.len() < 4 {
        parts.push("0");
    }
    parts.truncate(4);
    parts.join(",")
}

fn main() {
    println!("cargo::rustc-check-cfg=cfg(embedded_payload)");
    println!("cargo:rerun-if-env-changed=BLENHEIM_PRO_PAYLOAD");
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let ico = out.join("blenheim.ico");
    let icon_src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/icons/blenheim.ico");
    println!("cargo:rerun-if-changed={}", icon_src.display());
    std::fs::write(&ico, blenheim_core::icon::build_ico()).unwrap();
    println!("cargo:rerun-if-changed=build.rs");

    let target = std::env::var("TARGET").unwrap_or_default();
    if target.contains("windows") {
        let rc_path = out.join("blenheim.rc");
        let manifest = out.join("blenheim.manifest");
        std::fs::write(&manifest, blenheim_core::install::windows_application_manifest()).unwrap();
        let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "1.2.1".into());
        let numeric = version_commas(&blenheim_core::version::windows_file_version(&version));
        std::fs::write(
            &rc_path,
            format!(
                "1 ICON \"blenheim.ico\"\n1 24 \"blenheim.manifest\"\n1 VERSIONINFO\nFILEVERSION {numeric}\nPRODUCTVERSION {numeric}\nFILEFLAGSMASK 0x3fL\nFILEFLAGS 0\nFILEOS 0x40004L\nFILETYPE 0x1L\nBEGIN\n  BLOCK \"StringFileInfo\"\n  BEGIN\n    BLOCK \"040904B0\"\n    BEGIN\n      VALUE \"CompanyName\", \"Blenheim Pro\"\n      VALUE \"FileDescription\", \"Blenheim Pro\"\n      VALUE \"FileVersion\", \"{version}\"\n      VALUE \"InternalName\", \"BlenheimPro\"\n      VALUE \"OriginalFilename\", \"BlenheimPro.exe\"\n      VALUE \"ProductName\", \"Blenheim Pro\"\n      VALUE \"ProductVersion\", \"{version}\"\n    END\n  END\n  BLOCK \"VarFileInfo\"\n  BEGIN\n    VALUE \"Translation\", 0x409, 1200\n  END\nEND\n"
            ),
        )
        .unwrap();
        let windres = if target.contains("gnu") {
            "x86_64-w64-mingw32-windres"
        } else {
            "windres"
        };
        let status = std::process::Command::new(windres)
            .current_dir(&out)
            .args(["-O", "coff", "-i", "blenheim.rc", "-o", "blenheim.res"])
            .status()
            .unwrap_or_else(|err| panic!("{windres} failed to start: {err}"));
        if !status.success() {
            panic!("{windres} failed while embedding the icon and compatibility manifest");
        }
        let res = out.join("blenheim.res");
        println!("cargo:rustc-link-arg-bins={}", res.display());
    }

    if let Ok(payload) = std::env::var("BLENHEIM_PRO_PAYLOAD") {
        if std::path::Path::new(&payload).is_file() {
            std::fs::copy(&payload, out.join("payload.exe")).unwrap();
            println!("cargo:rustc-cfg=embedded_payload");
            println!("cargo:rerun-if-changed={payload}");
        }
    }
}
