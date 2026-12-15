#![allow(dead_code, unreachable_code)]
use exact_apple_tool::{build, ledger as reference, Result};
use std::{fs, path::Path};
mod adapter;

#[test]
fn host_requests() {
    let folder = Path::new("probe-fs");
    let bundle = folder.join("demo.app");
    fs::create_dir_all(bundle.join("data/deep")).unwrap();
    let path = folder.join("link.map");
    let exe = bundle.join("demo");
    let product = build::Product {
        bundle: bundle.clone(),
        executable: exe.clone(),
        identifier: String::new(),
        executable_bytes: 4,
        bundle_bytes: 5,
        ledger: Default::default(),
    };
    let read = || {
        assert_eq!(
            reference::product_link_map(&product).map_err(|e| e.to_string()),
            adapter::product_link_map(&product).map_err(|e| e.to_string())
        );
        assert_eq!(
            reference::of_bundle(&path, &bundle, &exe).map_err(|e| e.to_string()),
            adapter::of_bundle(&path, &bundle, &exe).map_err(|e| e.to_string())
        );
    };
    let _ = fs::remove_file(&path);
    read();
    fs::write(
        &path,
        b"# Object files:\n[0] x.o\n# Symbols:\nx\t3\t[0] \xff\n",
    )
    .unwrap();
    fs::write(&exe, b"demo").unwrap();
    fs::write(bundle.join("data/deep/info"), b"x").unwrap();
    use std::os::unix::ffi::OsStrExt;
    let raw = bundle.join(std::ffi::OsStr::from_bytes(b"bad-\xff"));
    if let Err(e) = fs::write(&raw, b"y") {
        // APFS rejects non-UTF-8 filenames. Check the actual error path.
        assert_eq!(
            reference::of_bundle(&raw, &bundle, &exe)
                .unwrap_err()
                .to_string(),
            adapter::of_bundle(&raw, &bundle, &exe)
                .unwrap_err()
                .to_string()
        );
        eprintln!("raw resource unavailable: {e}");
        fs::write(bundle.join("é"), b"y").unwrap();
    }
    read();
    let broken = bundle.join("data/deep/lost");
    let _ = fs::remove_file(&broken);
    std::os::unix::fs::symlink("none", &broken).unwrap();
    read();
    fs::remove_dir_all(folder).unwrap();
}
