// Inputs are relative entries and metadata. The same entries become a
// stream of ascending entries, exercising reverse insertion for K replay.
use exact_toolchain::{payload, Component, Component::*};
use serde_json::json;
use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};

pub fn emit(macho: &[u8], sim: &[u8], elf: &[u8], pe: &[u8], dll: &[u8]) {
    let ios = "aarch64-apple-ios";
    let simulator = "aarch64-apple-ios-sim";
    let linux = "x86_64-unknown-linux-gnu";
    let mac = "aarch64-apple-darwin";
    let win = "x86_64-pc-windows-msvc";
    let android = "aarch64-linux-android";
    let run = |component: Component, target: &str, strict: bool, entries: &[(&str, u8, &[u8])]| {
        let root = std::path::Path::new("fixture");
        fs::create_dir(root).unwrap();
        let mut data = vec![];
        for &(name, mode, bytes) in entries {
            let file = root.join(name);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            match mode {
                1 => symlink("missing", file).unwrap(),
                2 => fs::create_dir_all(file).unwrap(),
                _ => {
                    fs::write(&file, bytes).unwrap();
                    fs::set_permissions(
                        &file,
                        fs::Permissions::from_mode(if mode & 8 != 0 { 0o755 } else { 0o644 }),
                    )
                    .unwrap();
                }
            }
            data.push((
                name,
                mode,
                bytes.iter().map(|x| format!("{x:02x}")).collect::<String>(),
            ));
        }
        let verify = if std::env::args().nth(2).as_deref() == Some("bridge") {
            crate::bridge::verify_directory
        } else {
            payload::verify_directory
        };
        let result = verify(component, root, target, strict)
            .err()
            .map(|e| (e.code, e.reason, e.remedy));
        println!("{}", json!([component as u8, target, strict, data, result]));
        fs::remove_dir_all(root).unwrap();
    };
    run(ManagedRust, win, true, &[("rust/bin/cargo.exe", 3, dll)]);
    run(AndroidHost, android, true, &[]);
    run(
        AndroidHost,
        android,
        true,
        &[("libexact.so", 3, elf), ("META.JSON", 3, b"x")],
    );
    run(AndroidHost, android, true, &[("unexpected", 3, b"other")]);
    run(AndroidHost, ios, true, &[]);
    run(Core, "z\"ø", true, &[]);
    run(Core, "", false, &[]);
    run(Core, linux, true, &[("bad:name", 3, b"")]);
    run(Core, linux, true, &[("bad\\name", 3, b"")]);
    run(
        Core,
        linux,
        true,
        &[("b", 1, b""), ("a/z", 1, b""), ("a/a", 1, b"")],
    );
    run(
        Core,
        linux,
        false,
        &[("d/z", 3, b""), ("a/b", 3, b""), ("b", 3, b"")],
    );
    run(Core, linux, false, &[("bin/exact", 3, b"shell")]);
    run(Core, linux, true, &[("bin/exact", 3, b"shell")]);
    run(Core, linux, false, &[("bin/exact", 3, b"\x7fELF")]);
    run(Core, mac, false, &[("bin/exact", 3, macho)]);
    run(Core, mac, false, &[("bin/exact", 3, b"!<arch>\n")]);
    run(
        Core,
        win,
        false,
        &[("bin/exact.exe", 3, pe), ("bin/runtime.DLL", 3, dll)],
    );
    run(Core, win, false, &[("bin/exact.exe", 3, dll)]);
    run(Core, mac, true, &[("lib/app.so.2", 3, elf)]);
    run(
        Javascript,
        mac,
        false,
        &[("bin/bun", 3, b"\xca\xfe\xba\xbe")],
    );
    run(ManagedRust, mac, true, &[("rust/bin/rustc", 3, macho)]);
    run(ManagedRust, mac, true, &[("rust/bin/cargo", 11, macho)]);
    run(
        ManagedRust,
        mac,
        true,
        &[(
            "rust/lib/rustlib/aarch64-apple-darwin/bin/rust-lld",
            3,
            macho,
        )],
    );
    run(
        ManagedRust,
        mac,
        true,
        &[
            ("rust/lib/rustlib/x/bin/rust-lld", 3, b"x"),
            ("lib/x.so", 3, b"x"),
        ],
    );
    run(
        ManagedRust,
        win,
        true,
        &[
            ("Rust/Bin/Rustc.ExE", 3, pe),
            ("Rust/Bin/cargo.exe", 3, dll),
        ],
    );
    run(
        ManagedRust,
        win,
        true,
        &[(
            "RUST/LIB/RUSTLIB/X86_64-PC-WINDOWS-MSVC/BIN/RUST-LLD.EXE",
            3,
            dll,
        )],
    );
    run(WebBake, mac, true, &[("libexec/exact-web-bake", 3, macho)]);
    run(WebBake, win, true, &[("libexec/exact-web-bake.exe", 3, pe)]);
    run(
        IosHost,
        ios,
        true,
        &[("apple/x.a", 3, macho), ("manifest.json", 3, b"x")],
    );
    run(
        IosDevHost,
        ios,
        true,
        &[
            ("apple/App.app/PkgInfo", 3, b"APPL????"),
            ("apple/App.app/App", 3, macho),
        ],
    );
    run(
        IosSimHost,
        simulator,
        true,
        &[("apple/App.app/App", 3, sim)],
    );
    run(IosDevHost, ios, true, &[("a/_CodeSignature", 2, b"")]);
    run(IosSimHost, simulator, true, &[("a/_CodeSignature", 2, b"")]);
    run(Core, mac, true, &[("a/_CodeSignature", 2, b"")]);
    run(Core, "aarch64-unknown-linux-gnu", true, &[]);
    run(Core, "aarch64-unknown-linux-gnuX", true, &[]);
    run(ManagedRust, linux, true, &[("rust/bin/rustc", 3, b"")]);
    run(ManagedRust, linux, true, &[("rust/bin/rustc", 11, b"")]);
    run(WebBake, mac, true, &[("libexec/exact-web-bake", 11, macho)]);
    run(IosDevHost, ios, true, &[("_CodeSignature", 3, b"")]);
    run(IosSimHost, simulator, true, &[("_CodeSignature", 3, b"")]);
    run(IosDevHost, ios, true, &[("pkginfo", 3, b"")]);
    run(IosSimHost, ios, true, &[]);
    run(IosSimHost, simulator, true, &[("manifest.json", 3, b"")]);
    for ext in [
        "json",
        "txt",
        "h",
        "modulemap",
        "swift",
        "kt",
        "java",
        "plist",
        "md",
        "js",
        "mjs",
        "wasm",
    ] {
        run(
            AndroidHost,
            android,
            true,
            &[(&format!("data.{ext}"), 3, b""), ("x", 3, elf)],
        );
    }
    for component in [Browser, WebMotion, GameEngine, DebugSymbols] {
        run(component, "any", false, &[("anything", 3, b"")]);
    }
}

// OS messages are platform-specific. Compare the same paths on this host.
pub fn host() {
    use std::{
        ffi::OsStr,
        os::unix::{ffi::OsStrExt, net::UnixListener},
        path::Path,
    };
    let root = Path::new("host-entries");
    let compare = |label: &str, success: bool| {
        let result = |r: crate::Result<()>| r.err().map(|e| (e.code, e.reason, e.remedy));
        let target = "aarch64-apple-darwin";
        let expected = result(payload::verify_directory(Core, root, target, true));
        assert_eq!(expected.is_none(), success, "{label}");
        let actual = result(crate::bridge::verify_directory(Core, root, target, true));
        assert_eq!(actual, expected, "{label}");
        println!("{}", json!([label, expected]));
    };
    compare("absent root", false);
    fs::write(root, b"x").unwrap();
    compare("non-directory root", false);
    fs::remove_file(root).unwrap();
    fs::create_dir(root).unwrap();
    let socket = UnixListener::bind(root.join("sock")).unwrap();
    compare("non-regular entry", false);
    drop(socket);
    fs::remove_file(root.join("sock")).unwrap();
    let path = root.join(OsStr::from_bytes(b"bad-\xff"));
    match fs::write(&path, b"x") {
        Ok(()) => {
            compare("non-UTF-8 name", false);
            fs::remove_file(path).unwrap();
        }
        Err(e) if cfg!(target_os = "macos") && e.raw_os_error() == Some(92) => {
            println!(
                "{}",
                json!(["non-UTF-8 name", "unavailable", e.to_string()])
            );
        }
        Err(e) => panic!("failed creating invalid name: {e}"),
    }
    fs::create_dir(root.join("nested")).unwrap();
    symlink("..", root.join("nested/recur")).unwrap();
    compare("ancestor link", false);
    fs::remove_dir_all(root.join("nested")).unwrap();
    for i in (0..96).rev() {
        fs::write(root.join(format!("file-{i:02}")), b"").unwrap();
    }
    compare("repeated stack growth", true);
    symlink("nowhere", root.join("file-60a")).unwrap();
    symlink("nowhere", root.join("file-09b")).unwrap();
    compare("first sorted refusal", false);
    fs::remove_dir_all(root).unwrap();
}
