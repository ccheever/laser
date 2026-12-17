//! @ref LLP 0049.004#revision — source projection must be explicit
//! and its listing must be a reusable, ordinary region input.
use super::{LASER, Trial};
use std::process::Command;

#[test]
fn request_and_export_are_distinct_from_ordinary_builds() {
    let t = Trial::new("local-placement");
    t.write(
        "stream.lsrk",
        include_str!("../../../../examples/crossing/braid.lsrk"),
    );
    let run = |args: &[&str], ok: bool| {
        let out = Command::new(LASER)
            .args(args)
            .current_dir(&t.0)
            .output()
            .unwrap();
        assert_eq!(out.status.success(), ok, "{args:?} {out:?}");
        assert!(out.status.code().is_some());
        let stdout = String::from_utf8(out.stdout).unwrap();
        let stderr = String::from_utf8(out.stderr).unwrap();
        if !ok {
            if args[0] == "query" {
                assert!(
                    stderr.contains("region:") || stderr.contains("usage: laser query region"),
                    "{args:?} {stderr}"
                );
            } else if args.contains(&"--caller") {
                assert!(
                    stderr.contains("usage: laser test-region"),
                    "{args:?} {stderr}"
                );
            } else {
                let message = if cfg!(all(target_arch = "aarch64", target_os = "macos")) {
                    "local placement requires --exact-body --caller"
                } else {
                    "test-region requires a Darwin arm64 host"
                };
                assert!(stdout.contains(message), "{args:?} {stdout}");
            }
        }
        stdout
    };
    let req = "--place-arm64=braid,a=x9,b=x12";
    let query =
        |selector: &str, mode: &str| run(&["query", "region", "stream.lsrk", selector, mode], true);
    let listing = query(req, "--listing");
    assert!(listing.contains("place a = x9") && listing.contains("eor x.a, x.a, x.word"));
    t.write("saved.lsrm", &listing);
    let details = query(req, "--json");
    assert_eq!(details, query("saved.lsrm", "--json"));
    assert!(details.contains(r#""proved":false,"linked":false,"selectable":false"#));
    assert_eq!(
        query(req, "--value-input"),
        query("saved.lsrm", "--value-input")
    );
    for tail in [
        vec!["--place-arm64="],
        vec!["--place-arm64=braid,a="],
        vec!["--place-arm64=braid,a=x2,b=x2"],
        vec![req, "--listing", "--json"],
        vec![req, "--listing", "--value-input"],
        vec![req, "saved.lsrm"],
        vec!["saved.lsrm", "--listing"],
        vec![req, req],
    ] {
        let mut args = vec!["query", "region", "stream.lsrk"];
        args.extend(tail);
        assert!(run(&args, false).is_empty(), "{args:?}");
    }
    t.write("cases", "[3,7,1] => 1 [3,7,9]\n");
    for flags in [vec![], vec!["--exact-body"], vec!["--caller", "checked"]] {
        let mut args = vec![
            "test-region",
            "stream.lsrk",
            req,
            "--replay",
            "cases",
            "--json",
        ];
        args.extend(flags);
        let result = run(&args, false);
        assert!(!result.contains(r#""passed":true"#));
    }
}
