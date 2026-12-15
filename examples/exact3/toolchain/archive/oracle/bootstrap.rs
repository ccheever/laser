use super::*;
use std::{ffi::OsString, os::unix::ffi::OsStringExt};
include!("selectors.rs");

fn compare(raw: Vec<OsString>, supported: bool, windows: bool, emit: bool) -> bool {
    let target = if supported { "host" } else { "" };
    let (os, arch) = ("test-os", "arch");
    let mut launch = None;
    let expected = reference(raw.clone(), target, windows, os, arch, &mut launch);
    let actual = driver::bootstrap(raw.clone(), target, windows, os, arch);
    let (op, flags, i, j, reason) = match (expected, actual) {
        (Ok((tag, flags, i, j)), Ok((op, plan, decoded, text))) => {
            assert_eq!(
                (tag, flags, i, j),
                (op, plan[1], plan[2] as usize, plan[3] as usize),
                "{raw:?}"
            );
            assert!(text.is_empty());
            assert_eq!(
                decoded,
                raw.iter().map(|s| s.to_str().unwrap()).collect::<Vec<_>>()
            );
            (tag, flags, i, j, text)
        }
        (Err(e), Ok((10, plan, _, text))) => {
            assert_eq!(e.code, "toolchain.usage");
            assert_eq!(text, e.reason);
            assert!(e.remedy.is_none());
            assert_eq!(raw[plan[2] as usize], "--");
            let (flags, split) = launch.expect("update reached origin resolution");
            assert_eq!((flags, split), (plan[1], plan[2] as usize));
            (10, flags, split, 0, text)
        }
        (Err(e), Err(g)) => {
            assert_eq!(
                (e.code, &e.reason, &e.remedy),
                (g.code, &g.reason, &g.remedy),
                "{raw:?}"
            );
            assert_eq!(launch, None);
            let tag = match e.code {
                "toolchain.argument-encoding" => 11,
                "toolchain.unsupported-host" => 12,
                "toolchain.usage" => 13,
                _ => unreachable!(),
            };
            (tag, 0, 0, 0, e.reason)
        }
        other => panic!("{raw:?} {other:?}"),
    };
    if emit {
        let words = raw
            .iter()
            .map(|s| encoded(s.as_encoded_bytes()))
            .collect::<Vec<_>>();
        println!(
            "{}",
            json!(["boot", words, supported, windows, op, flags, i, j, reason])
        );
    }
    op < 10
}
pub fn fixed() {
    for words in [
        &[][..],
        &["target"],
        &["target", ""],
        &["verify-payload", "core", "any", "."],
        &["verify-payload", "core", "any"],
        &["pack", "d", "c", "t", "o", "part", "file"],
        &[
            "pack",
            "--verify-payload",
            "d",
            "c",
            "t",
            "o",
            "part",
            "file",
        ],
        &[
            "pack",
            "d",
            "c",
            "t",
            "o",
            "part",
            "file",
            "--verify-payload",
        ],
        &[
            "pack",
            "--verify-payload",
            "c",
            "t",
            "o",
            "part",
            "file",
            "--verify-payload",
        ],
        &["pack", "d", "c", "t", "o", "part", "file", "--verify"],
        &["pack", "d", "c", "t", "o", "part"],
        &["trust-root", "app", "root"],
        &["trust-root", "app"],
        &["--releases"],
        &["--releases", "org", "app"],
        &["--releases", "org", "app", ""],
        &["--releases", "--", "app"],
        &["--releases", "org", "-"],
        &["--releases", "", ""],
        &[
            "--releases",
            "--json",
            "org",
            "--airgapped-origin",
            "app",
            "--all-pages",
        ],
        &["a", "b", "c", "--"],
        &["--", "b", "c", "--", "run"],
        &["a", "--", "c", "--", "run"],
        &["a", "b", "--", "run"],
        &["a", "b", "c", "--", "--"],
        &["a", "b", "c", "--", "--", "update"],
        &["a", "δ", "💡", "--", "cmd", "--bad"],
    ] {
        let raw: Vec<OsString> = words.iter().map(OsString::from).collect();
        for (supported, win) in [(true, false), (true, true), (false, false)] {
            compare(raw.clone(), supported, win, true);
        }
    }
    for a in ["--all-pages", "--json", "--airgapped-origin", "--bad"] {
        for b in ["--all-pages", "--json", "--airgapped-origin", "--bad"] {
            compare(
                ["--releases", a, "org", b, "app"]
                    .map(OsString::from)
                    .to_vec(),
                true,
                false,
                true,
            );
        }
    }
    for flags in [
        &[][..],
        &["--verify"],
        &["--airgapped-origin"],
        &["--verify", "--airgapped-origin"],
        &["--airgapped-origin", "--verify"],
        &["--verify", "--verify"],
        &["--airgapped-origin", "--airgapped-origin"],
        &[""],
        &["other"],
    ] {
        for child in [
            &["normal"][..],
            &["update"],
            &["update", "--check"],
            &["update", "--core-only"],
            &["update", "-"],
            &["update", "--check", "--core-only"],
        ] {
            let raw = ["app", "origin", "cache"]
                .iter()
                .chain(flags)
                .chain(["--"].iter())
                .chain(child)
                .map(OsString::from)
                .collect();
            compare(raw, true, false, true);
        }
    }
    for word in [vec![0xff], vec![0xc3], vec![0xed, 0xa0, 0x80]] {
        for supported in [true, false] {
            compare(
                vec!["target".into(), OsString::from_vec(word.clone())],
                supported,
                false,
                true,
            );
        }
    }
}
pub fn random(next: &mut impl FnMut() -> u64) -> bool {
    let mut raw = match next() % 9 {
        0 => vec!["target"],
        1 => vec!["pack", "d", "c", "t", "o", "part", "file"],
        2 => vec![
            "pack",
            "--verify-payload",
            "d",
            "c",
            "t",
            "o",
            "part",
            "file",
        ],
        3 => vec!["verify-payload", "core", "t", "d"],
        4 => vec!["trust-root", "a", "file"],
        5 => vec!["--releases", "org", "app"],
        6 => vec!["a", "b", "c", "--", "update", "--check"],
        7 => vec!["a", "b", "c", "--verify", "--", "tool"],
        _ => vec![],
    };
    let options = [
        "--",
        "--json",
        "--verify",
        "--verify-payload",
        "--airgapped-origin",
        "--all-pages",
        "--core-only",
        "--check",
        "-",
        "λ",
        "",
        "--releases",
        "update",
        "tools",
    ];
    for _ in 0..next() % 6 {
        let at = next() as usize % (raw.len() + 1);
        if next() % 4 == 0 && at < raw.len() {
            raw.remove(at);
        } else {
            raw.insert(at, options[next() as usize % options.len()]);
        }
    }
    let mut args = raw.iter().map(OsString::from).collect::<Vec<_>>();
    if next() % 23 == 0 {
        args.push(OsString::from_vec(vec![0xf5, next() as u8]))
    }
    compare(args, next() % 9 != 0, next() % 2 == 0, false)
}
