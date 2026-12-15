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
    // Both sides of each changed Debug interval, from the pinned Rust table.
    run(Core, "\u{557}\u{558}\u{559}\u{55a}\u{58a}\u{58b}\u{58c}\u{58d}\u{58e}\u{115e}\u{115f}\u{1160}\u{1161}\u{1162}", true, &[]);
    run(Core, "\u{208e}\u{208f}\u{2090}\u{2091}\u{209c}\u{209d}\u{209e}\u{209f}\u{20a0}\u{20a1}\u{20c1}\u{20c2}\u{20c3}\u{20c4}", true, &[]);
    run(Core, "\u{20c5}\u{20c6}\u{2e5f}\u{2e60}\u{2e61}\u{2e63}\u{2e64}\u{2e65}\u{3163}\u{3164}\u{3165}\u{3166}\u{a7dc}\u{a7dd}", true, &[]);
    run(Core, "\u{a7de}\u{a7df}\u{a7e1}\u{a7e2}\u{a7e3}\u{a7e4}\u{ab6b}\u{ab6c}\u{ab6d}\u{ab6e}\u{ab6f}\u{ff9d}\u{ff9e}\u{ff9f}", true, &[]);
    run(Core, "\u{ffa0}\u{ffa1}\u{ffa2}\u{107ba}\u{107bb}\u{107bc}\u{107bf}\u{107c0}\u{107c1}\u{10ec8}\u{10ec9}\u{10eca}\u{10ecb}\u{10ecc}", true, &[]);
    run(Core, "\u{10ed8}\u{10ed9}\u{10eda}\u{10eee}\u{10eef}\u{10ef0}\u{11b09}\u{11b0a}\u{11b0b}\u{11b0c}\u{11df0}\u{11df1}\u{11df2}\u{11df3}", true, &[]);
    run(Core, "\u{1246e}\u{1246f}\u{12470}\u{12471}\u{12474}\u{12475}\u{12476}\u{1247f}\u{12480}\u{12481}\u{1254f}\u{12550}\u{12551}\u{12686}", true, &[]);
    run(Core, "\u{12687}\u{12688}\u{18cd5}\u{18cd6}\u{18cd7}\u{18cda}\u{18cdb}\u{18cdc}\u{18d1e}\u{18d1f}\u{18d20}\u{18d21}\u{18d22}\u{18dff}", true, &[]);
    run(Core, "\u{18e00}\u{18e01}\u{19191}\u{19192}\u{19193}\u{1919f}\u{191a0}\u{191a1}\u{191d2}\u{191d3}\u{191d4}\u{1b122}\u{1b123}\u{1b124}", true, &[]);
    run(Core, "\u{1b128}\u{1b129}\u{1b12a}\u{1b167}\u{1b168}\u{1b169}\u{1b16a}\u{1ced1}\u{1ced2}\u{1ced3}\u{1ced4}\u{1ced5}\u{1ced6}\u{1cedc}", true, &[]);
    run(Core, "\u{1cedd}\u{1cede}\u{1cedf}\u{1cee0}\u{1cee1}\u{1cef0}\u{1cef1}\u{1cef2}\u{1cefd}\u{1cefe}\u{1ceff}\u{1d1ea}\u{1d1eb}\u{1d1ec}", true, &[]);
    run(Core, "\u{1d1ff}\u{1d200}\u{1d201}\u{1d252}\u{1d253}\u{1d254}\u{1d25a}\u{1d25b}\u{1d25c}\u{1d25d}\u{1d25e}\u{1d25f}\u{1d260}\u{1d261}", true, &[]);
    run(Core, "\u{1d27f}\u{1d280}\u{1d281}\u{1d6a5}\u{1d6a6}\u{1d6a7}\u{1d6a8}\u{1daff}\u{1db00}\u{1db01}\u{1db1c}\u{1db1d}\u{1db1e}\u{1df1e}", true, &[]);
    run(Core, "\u{1df1f}\u{1df20}\u{1df24}\u{1df25}\u{1df26}\u{1df2a}\u{1df2b}\u{1df2c}\u{1df81}\u{1df82}\u{1df83}\u{1df8f}\u{1df90}\u{1df91}", true, &[]);
    run(Core, "\u{1df96}\u{1df97}\u{1df98}\u{1dfcc}\u{1dfcd}\u{1dfce}\u{1dfff}\u{1e000}\u{1e001}\u{1f1ad}\u{1f1ae}\u{1f1af}\u{1f1b0}\u{1f6d8}", true, &[]);
    run(Core, "\u{1f6d9}\u{1f6da}\u{1f6db}\u{1f7d9}\u{1f7da}\u{1f7db}\u{1f7dc}\u{1f7dd}\u{1f7f0}\u{1f7f1}\u{1f7f2}\u{1f7ff}\u{1f800}\u{1f801}", true, &[]);
    run(Core, "\u{1fa8a}\u{1fa8b}\u{1fa8c}\u{1fa8d}\u{1fa8e}\u{1fa8f}\u{1facb}\u{1facc}\u{1facd}\u{1face}\u{1fadc}\u{1fadd}\u{1fade}\u{1fadf}", true, &[]);
    run(Core, "\u{1faea}\u{1faeb}\u{1faec}\u{1faed}\u{1faf8}\u{1faf9}\u{1fafa}\u{1fafb}\u{1fafc}\u{2b81d}\u{2b81e}\u{2b81f}\u{2b820}\u{3cfff}", true, &[]);
    run(Core, "\u{3d000}\u{3d001}\u{3fc3f}\u{3fc40}\u{3fc41}", true, &[]);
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
