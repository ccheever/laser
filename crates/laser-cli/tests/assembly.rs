//! Select assembly explicitly. A portable verification result never covers an override.
#![cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]

use std::{
    fs,
    process::{Command, Output},
};
const K: &str = include_str!("../../../examples/native_bits.lsrk");
#[test]
fn modes_are_visible_and_never_share_portable_objects() {
    let root = std::env::temp_dir().join(format!("laser-asm-cli-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    fs::write(root.join("bits.lsrk"), K).unwrap();
    let run = |args: &[&str]| -> Output {
        Command::new(env!("CARGO_BIN_EXE_laser"))
            .current_dir(&root)
            .env("LASER_CACHE_DIR", root.join("cache"))
            .args(args)
            .output()
            .unwrap()
    };
    let ok = |args: &[&str]| {
        let output = run(args);
        assert!(
            output.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    };
    for flags in [
        &["--asm", "--check-asm"][..],
        &["--asm", "--asm"],
        &["--asm", "--guard-loops"],
        &["--asm", "--owner", "Bits"],
        &["--asm", "--lean"],
        &["--asm", "--target=wasm32"],
        &["--asm", "--target", "x86_64"],
        &["--asm=arm64"],
        &["--check-asm=yes"],
        &["--static-lib", "--asm"],
        &["--static-lib", "--check-asm"],
        &["--symbol-prefix", "--asm"],
        &["--symbol-prefix", "--check-asm"],
    ] {
        let mut args = vec!["build", "bits.lsrk", "--emit-abi", "out"];
        args.extend_from_slice(flags);
        assert!(!run(&args).status.success(), "{args:?}");
    }
    for cmd in ["test", "verify", "check"] {
        assert!(!run(&[cmd, "bits.lsrk", "--asm"]).status.success());
    }
    assert!(
        !run(&["build", "bits.lsrk", "--emit-abi", "--asm"])
            .status
            .success()
    );
    assert!(!root.join("out/bits.c").exists());
    let report = ok(&["verify", "bits.lsrk", "--json"]);
    assert!(report.contains(r#""scope":"portable-k","assembly_verified":false"#));
    let build = [
        "build",
        "bits.lsrk",
        "--release",
        "--json",
        "--emit-abi",
        "out",
    ];
    ok(&build);
    let read = || fs::read_to_string(root.join("out/bits.c")).unwrap();
    let portable = read();
    assert!(!portable.contains("Trusted K assembly"));
    for (flag, mode) in [("--asm", "trusted"), ("--check-asm", "differential")] {
        let mut args = build.to_vec();
        args.push(flag);
        let status = ok(&args);
        assert!(
            status.contains(&format!(
                r#""mode":"{mode}","functions":["swap","mix"]}},"lean_ir":null"#
            )),
            "{status}"
        );
        assert!(status.contains(r#""checks_elided":0"#));
        assert!(read().starts_with(&format!("// Laser K {mode} assembly")));
        assert_eq!(read().contains("__k_reference_"), mode == "differential");
    }
    ok(&build);
    assert_eq!(read(), portable);
    fs::remove_dir_all(&root).unwrap();
}
