use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
fn expected(pattern: &str, raw: &[u8]) -> i32 {
    let (pattern, include) = pattern
        .strip_prefix('!')
        .map_or((pattern, true), |p| (p, false));
    let pattern = pattern
        .strip_prefix("./")
        .unwrap_or(pattern)
        .trim_end_matches('/');
    let options = glob::MatchOptions {
        require_literal_separator: true,
        ..Default::default()
    };
    if glob::Pattern::new(pattern)
        .is_ok_and(|pat| pat.matches_path_with(Path::new(OsStr::from_bytes(raw)), options))
    {
        if include { 1 } else { 2 }
    } else {
        0
    }
}
#[cfg(not(sweep))]
fn main() {
    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }
    for (pattern, raw) in [
        ("[a-a]", "A"),
        ("[a-c]", "B"),
        ("[axb]", "x"),
        ("[a-]", "-"),
    ] {
        println!(
            "{}\t{}\t{}",
            hex(pattern.as_bytes()),
            hex(raw.as_bytes()),
            expected(pattern, raw.as_bytes())
        );
    }
    for pattern in [
        "",
        "!",
        ".",
        "./",
        "./apps/*/",
        "!apps/a",
        "apps/**",
        "**",
        "**/a",
        "**/**/a",
        "*/?",
        "*.contract",
        "x**",
        "**x",
        "***",
        "[",
        "[!]",
        "[]]",
        "[!a-b]",
        "[a-Z]",
        "[A-Z]",
        "[!-]",
        "[β-δ]",
        "[a/]*",
        "?",
        "a/*/b",
        "A",
        "[a-c]",
        "[a-cx-z]",
    ] {
        for raw in [
            &b""[..],
            b"a",
            b"B",
            b".",
            b"apps/a",
            b"apps/x/a",
            b"x.contract",
            b"/",
            b"]",
            "γ".as_bytes(),
            b"\xff",
        ] {
            println!(
                "{}\t{}\t{}",
                hex(pattern.as_bytes()),
                hex(raw),
                expected(pattern, raw)
            );
        }
    }
}

#[cfg(sweep)]
#[path = "abi/glob.rs"]
mod bindings;
#[cfg(sweep)]
fn main() {
    let mut seed = 0x44a1be37u64;
    let mut next = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as usize % n
    };
    let mut matched = 0;
    let mut excluded = 0;
    let mut count = 0;
    let mut cells = Vec::new();
    let atoms = [
        "", "a", "A", "b", "Z", "x", "β", "𐍈", ".", "..", "/", "//", "*", "**", "[", "?", "!",
        "\0", "\n", "]", "-",
    ];
    let pats = [
        "*", "?", ".", "/", "**/", "/**/", "[A-B]", "[!a]", "[a-Z]", "[!a-z]", "[a-c]", "[а-ℜ]",
        "[/-x]", "[]]", "[!]]", "[?-z]", "[a-zA-Z]", "*/*", "???",
    ];
    for i in 0..1_000_000 {
        let mut path = String::new();
        let mut pattern = ["", "./", "!", "!./"][next(4)].to_owned();
        for _ in 0..next(12) {
            let piece = atoms[next(atoms.len())];
            path += piece;
            pattern += match next(5) {
                0 => atoms[next(atoms.len())],
                1 | 2 => pats[next(pats.len())],
                _ => piece,
            };
        }
        if i % 7 == 0 {
            pattern += "///";
        }
        if i % 4096 == 0 {
            path += "α";
            pattern += "[α-β]";
        }
        let mut raw = path.into_bytes();
        if i % 8 == 0 {
            raw.insert(next(raw.len() + 1), (i / 8) as u8);
        }
        cells.resize(raw.len() + 1, 0);
        let got = bindings::cli_workspace_glob(pattern.as_bytes(), &raw, &mut cells).unwrap();
        let want = expected(&pattern, &raw);
        assert_eq!(got, want, "{i} {pattern:?} {raw:?}");
        if got == 1 {
            matched += 1;
        }
        if got == 2 {
            excluded += 1;
        }
        count += 1;
    }
    println!("seed 44a1be37 glob {count} include {matched} exclude {excluded}");
}
