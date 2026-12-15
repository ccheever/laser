// Include the exact private helper bodies and the match from verify_walk.
// Stop at the first requested byte parser, before performing that parse.
// The separate parser comparisons include the actual results and text.
use super::{Component, Target};
use std::{fs, os::unix::fs::PermissionsExt, path::Path};
type Choice = std::result::Result<(), u32>;

fn verify_android_so(_: &[u8], _: &str) -> Choice {
    Err(5)
}
fn verify_ios_binary(_: &[u8], _: &str, archive: bool) -> Choice {
    Err(6 + archive as u32)
}
fn verify_ios_unsigned_binary(_: &[u8], _: &str, sim: bool) -> Choice {
    Err(8 + sim as u32)
}
fn verify_windows_image(_: &[u8], _: &str, dll: bool) -> Choice {
    assert!(dll);
    Err(4)
}
fn verify_host_executable(_: &[u8], target: &str, _: &str) -> Choice {
    Err(Target::ALL.iter().position(|v| v.tag() == target).unwrap() as u32)
}
fn bad(_: &str, msg: &str, _: &str) -> u32 {
    match msg {
        "unrecognized non-metadata file in android-host payload" => 81,
        "prebuilt iOS host payload must not contain _CodeSignature" => 82,
        "prebuilt iOS simulator host payload must not contain _CodeSignature" => 83,
        "toolchain command lacks executable permission" => 84,
        _ => panic!("unknown stock refusal {msg}"),
    }
}
include!("file_reference.rs");

pub(super) fn run() {
    use Component::*;
    let components = [
        Core,
        Javascript,
        Browser,
        WebMotion,
        WebBake,
        IosHost,
        IosDevHost,
        IosSimHost,
        AndroidHost,
        GameEngine,
        ManagedRust,
        DebugSymbols,
    ];
    let names = [
        "bin/tool",
        "bin/runtime.dll",
        "bin/EXACT.DlL",
        "bin/.dll",
        "bin/a.so.3",
        "a.SO",
        "name.so.gz",
        "x/.so",
        "λ.δ.so",
        "x.a",
        "_CodeSignature",
        "Payload/PkgInfo",
        "p/_CodeSignature",
        "x.json",
        "x.Js",
        "x.swift",
        "prefix/x.modulemap",
        "x.WASM",
        "x.java",
        "λ.txt",
        "a.b.h",
        "x.KT",
        "b.plist",
        "x.MD",
        "a.MjS",
        "x.json.",
        "x/.json",
        "x.tar",
        "libexec/exact-web-bake",
        "libexec/exact-web-bake.exe",
        "rust/bin/rustc",
        "rust/bin/rustc.exe",
        "RUST/BIN/CARGO.EXE",
        "rust/bin/cargo",
        "bin/tool\n",
    ];
    let data: &[&[u8]] = &[
        b"",
        b"\x7fEL",
        b"\x7fELF",
        b"!<arch>\n",
        b"\xfe\xed\xfa\xcf",
        b"\xcf\xfa\xed\xfe",
        b"\xca\xfe\xba\xbe",
        b"\xbe\xba\xfe\xca",
        b"\xca\xfe\xba\xbf",
        b"\xbf\xba\xfe\xca",
        b"MZ",
    ];
    let meta = [0o644, 0o755].map(|mode| {
        let p = Path::new("mode-fixture");
        fs::write(p, []).unwrap();
        fs::set_permissions(p, fs::Permissions::from_mode(mode)).unwrap();
        let value = fs::metadata(p).unwrap();
        fs::remove_file(p).unwrap();
        value
    });
    let seed = 0x7874635f70617468u64;
    let mut rng = super::Rng(seed);
    let mut counts = [0usize; 85];
    for i in 0..1_000_000 {
        let host = rng.at(4);
        let target = Target::ALL[host].tag();
        let comp = components[rng.at(components.len())];
        let strict = rng.at(2) != 0;
        let exec = rng.at(2);
        let bytes = data[rng.at(data.len())];
        let mut rel = if i % 8 == 0 {
            let suffix = if host == 3 { ".exe" } else { "" };
            format!("rust/lib/rustlib/{target}/bin/rust-lld{suffix}")
        } else {
            names[rng.at(names.len())].to_owned()
        };
        match i % 7 {
            1 => rel.make_ascii_uppercase(),
            2 => rel.make_ascii_lowercase(),
            3 => rel.push(char::from(b'a' + rng.at(26) as u8)),
            4 => rel.insert_str(0, "sub/"),
            _ => {}
        }
        let stock = choose(comp, &rel, target, strict, &meta[exec], bytes)
            .err()
            .unwrap_or(10);
        let k = crate::xtc::xtc_file(
            comp as u32,
            host as u32,
            strict,
            exec != 0,
            target.as_bytes(),
            rel.as_bytes(),
            bytes,
        )
        .unwrap();
        assert_eq!(
            stock, k,
            "seed {seed} case {i}, {comp:?} {rel:?} {target} strict={strict} mode={exec} {bytes:?}"
        );
        counts[k as usize] += 1;
    }
    for i in (0..=10).chain(81..=84) {
        assert_ne!(counts[i], 0, "unvisited parser or refusal {i}");
    }
    let refused: usize = counts[81..].iter().sum();
    println!(
        "{}",
        serde_json::json!({"seed":seed,"kind":"file","ok":1000000-refused,"refused":refused,"decisions":&counts[..]})
    );
}
