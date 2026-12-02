use shinki_emu_build::{write_core_build_manifest, BuildAsset, CoreBuildManifest};
use std::{env, path::PathBuf};

fn main() {
    for name in ["HOST", "TARGET", "PROFILE"] {
        println!("cargo:rerun-if-env-changed={name}");
    }
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=Cargo.toml");
    let mut manifest = CoreBuildManifest::new("sena-rs", "rust-cdylib")
        .expect("Cargo must provide the core build target and profile");
    if manifest.target.ends_with("-apple-darwin") {
        println!("cargo:rustc-cdylib-link-arg=-Wl,-install_name,@rpath/libshinki_emu_sena_rs.dylib");
    } else if manifest.target.contains("-apple-ios") {
        println!("cargo:rustc-cdylib-link-arg=-Wl,-install_name,@rpath/sena-rs.framework/sena-rs");
    }
    assert!(
        matches!(
            manifest.target.as_str(),
            "x86_64-pc-windows-msvc"
                | "x86_64-unknown-linux-gnu"
                | "aarch64-linux-android"
                | "x86_64-linux-android"
                | "aarch64-apple-darwin"
                | "x86_64-apple-darwin"
                | "aarch64-apple-ios"
                | "aarch64-apple-ios-sim"
                | "x86_64-apple-ios"
        ),
        "sena-rs embedded adapter requires a supported Windows, Linux, Android or Apple target"
    );
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("locating the fork source root");
    manifest.licenses = vec![
        BuildAsset { source: root.join("LICENSE-MPL-2.0"), dest: "licenses/sena-rs/LICENSE-MPL-2.0".into() },
        BuildAsset {
            source: root.join(".shinki/MS-PGothic.txt"),
            dest: "licenses/sena-rs/MS-PGothic.txt".into(),
        },
        BuildAsset {
            source: root.join("crates/na_wmv_player/LICENSE-LGPL-2.1"),
            dest: "licenses/sena-rs/LICENSE-LGPL-2.1".into(),
        },
        BuildAsset {
            source: root.join("crates/na_wmv_player/UPSTREAM.md"),
            dest: "licenses/sena-rs/WMV-WMA-NOTICE.md".into(),
        },
        BuildAsset {
            source: root.join("crates/na_mpeg2_decoder/UPSTREAM.md"),
            dest: "licenses/sena-rs/MPEG-NOTICE.md".into(),
        },
        BuildAsset {
            source: root.join(".shinki/DECODER-RELINK.md"),
            dest: "licenses/sena-rs/DECODER-RELINK.md".into(),
        },
    ];
    write_core_build_manifest(&manifest).expect("writing sena-rs core-build.json");
}
