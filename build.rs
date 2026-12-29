use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn watch_dir_recursive(dir: &Path) {
    println!("cargo:rerun-if-changed={}", dir.display());
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            watch_dir_recursive(&path);
        } else if path.is_file() {
            println!("cargo:rerun-if-changed={}", path.display());
        }
    }
}

#[path = "src/workshop/compiler.rs"]
mod workshop;

fn main() {
    println!("cargo:rerun-if-changed=src/workshop/compiler.rs");
    println!("cargo:rerun-if-changed=workshop/packs");
    let catalog = workshop::compile(Path::new("workshop/packs"))
        .unwrap_or_else(|e| panic!("workshop/packs: {e}"));
    let out = std::env::var_os("OUT_DIR").unwrap();
    std::fs::write(Path::new(&out).join("workshop.rs"), catalog).unwrap();
    // A Rust symbol alone is not an entry in the Windows executable's
    // export table. Tell the MSVC linker these are data, not functions.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc")
    {
        for name in [
            "NvOptimusEnablement",
            "AmdPowerXpressRequestHighPerformance",
        ] {
            println!("cargo:rustc-link-arg-bin=nanhu=/EXPORT:{name},DATA");
        }
    }

    // A fresh clone uses generated signage and no bundled recording.
    // Existing local installations can keep their private artwork and track.
    for (flag, paths) in [
        ("local_mj", &["assets/visitors/mj.mesh"][..]),
        ("local_guest", &["assets/visitors/guest.mesh"][..]),
        (
            "local_marks",
            &["assets/whut-mark.png", "assets/whut-signature.png"][..],
        ),
        ("local_track", &["web/zhuoyue.mp3"][..]),
        ("nanhu_bgm", &["web/bgm_nanhu.mp3"][..]),
    ] {
        println!("cargo:rustc-check-cfg=cfg({flag})");
        for file in paths {
            // Watch the directory when a local file is missing. Watching a
            // nonexistent file would make Cargo rebuild on every invocation.
            let path = Path::new(file);
            let watch = if path.is_file() {
                path
            } else {
                path.parent().unwrap()
            };
            println!("cargo:rerun-if-changed={}", watch.display());
        }
        if paths.iter().all(|file| Path::new(file).is_file()) {
            println!("cargo:rustc-cfg={flag}");
        }
    }

    // Optional private Pro edition injection (desktop-only, never included in open-source git).
    println!("cargo:rustc-check-cfg=cfg(pro_edition)");
    println!("cargo:rerun-if-env-changed=NANHU_PRO");
    println!("cargo:rerun-if-env-changed=NANHU_PRO_PRODUCT_KEY");
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let pro_dir = manifest_dir.join("pro");
    let pro_mod = pro_dir.join("mod.rs");
    if pro_dir.is_dir() {
        watch_dir_recursive(&pro_dir);
    } else {
        println!("cargo:rerun-if-changed={}", manifest_dir.display());
    }
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let pro_enabled = env::var("NANHU_PRO").ok().as_deref() == Some("1")
        && pro_mod.is_file()
        && target_arch != "wasm32";
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let pro_entry = out_dir.join("pro_entry.rs");
    if pro_enabled {
        println!("cargo:rustc-cfg=pro_edition");
        let abs_mod = pro_mod
            .canonicalize()
            .unwrap_or(pro_mod)
            .to_string_lossy()
            .replace('\\', "/");
        let abs_mod = abs_mod.strip_prefix("//?/").unwrap_or(&abs_mod);
        let code = format!("#[path = \"{abs_mod}\"]\nmod imp;\npub(crate) use imp::*;\n");
        fs::write(&pro_entry, code).expect("write OUT_DIR/pro_entry.rs");
    } else {
        fs::write(&pro_entry, "").expect("write empty OUT_DIR/pro_entry.rs");
    }
}
