use std::path::Path;

#[path = "src/workshop/compiler.rs"]
mod workshop;

fn main() {`r`n    println!("cargo:rustc-check-cfg=cfg(pro_edition)");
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
}

