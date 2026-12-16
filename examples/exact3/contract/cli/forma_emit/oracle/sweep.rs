#![allow(dead_code)]
include!("abi/emit.rs");
include!("packet.rs");
include!("original.rs");

type Parser = fn(&[u8], &mut [u32]) -> Result<u32, ffi::LaserError>;
type Reference = fn(&[String]) -> Result<[Option<String>; 4], u32>;
const VERBS: [(&str, Reference, Parser); 4] = [
    ("forma_gen_run", forma_gen, ffi::cli_forma_gen_run),
    ("forma_export_run", forma_export, ffi::cli_forma_export_run),
    ("forma_import_run", forma_import, ffi::cli_forma_import_run),
    (
        "forma_import_css_run",
        forma_import_css,
        ffi::cli_forma_import_css_run,
    ),
];

fn args(words: &[&str], capture: bool) {
    let input = packet(0, 0, words);
    let words: Vec<_> = words.iter().map(|s| s.to_string()).collect();
    for (key, reference, parse) in VERBS {
        let expected = reference(&words);
        let mut ids = [u32::MAX; 4];
        let code = parse(&input, &mut ids).unwrap();
        let result = if code == 0 {
            Ok(ids.map(|id| words.get(id as usize).cloned()))
        } else {
            Err(code)
        };
        assert_eq!(result, expected, "{key} {words:?}");
        if capture {
            print!("{key} ");
            for b in &input {
                print!("{b:02x}");
            }
            print!(" {code:02x}");
            if let Ok(values) = expected {
                for arg in values {
                    let i = arg
                        .map(|s| words.iter().position(|w| *w == s).unwrap())
                        .unwrap_or(255);
                    print!("{i:02x}");
                }
            }
            println!();
        }
    }
}

fn main() {
    if let Some(mode) = std::env::args().nth(1) {
        if mode=="parts" { return part_cases(); }
        if mode=="walk" { return walk_cases(); }
        if mode=="seams" || mode=="seam-sweep" {
            path_cases(mode=="seams");
            turn_cases(mode=="seams");
            return;
        }
    }
    if std::env::args().nth(1).is_none() {
        for words in [
            vec![],
            vec!["-h"],
            vec!["-bad", "--help"],
            vec!["ts"],
            vec!["ts", "app"],
            vec!["app", "rust"],
            vec!["swift", "app", "-o", "dst"],
            vec!["kotlin", "app", "-o"],
            vec!["ts", "-o", "one", "-o", "two", "file"],
            vec!["dtcg", "file"],
            vec!["-o", "a", "dtcg", "b"],
            vec!["shadcn", "s", "--app", "dir", "--prefix", "a"],
            vec!["--prefix", "-x", "tailwind", "css"],
            vec!["source", "--app", "dir"],
            vec!["x", "y", "z"],
            vec!["--app"],
            vec!["", "ts"],
            vec!["--app", "x", "y", "--app", "z"],
            vec!["--unknown"],
        ] {
            args(&words, true);
        }
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("bench") {
        parts_bench();
        walk_bench();
        cascade_bench();
        return retry_bench();
    }
    more_cases();
    let mut seed = 0xc0ffeeu32;
    let mut random = |n: usize| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as usize % n
    };
    let argv = [
        "ts", "a", "b", "dtcg", "swift", "rust", "kotlin", "--app", "-o", "-h", "--help",
        "--prefix", "--", "",
    ];
    let parts = [
        "",
        "\t",
        "\r\n",
        "!",
        "important",
        " !IMPORTANT",
        "\u{2003}",
        "\0",
        "\x7f",
        "(",
        ")",
        "var(",
        "VAR(--",
        "x",
        "--x",
        "'",
        "\"",
        ".",
        "..",
        "/",
        "é",
        "1",
        "-",
        "_",
        "calc(",
        ",",
        "  ",
    ];
    let selectors = [
        "html",
        " :ROOT ",
        ".dark",
        "[name]",
        "body",
        "",
        "@MEDIA (prefers-color-scheme:dark)",
        "@media (prefers-color-scheme: dark)",
    ];
    let mut dst = [0u8; 2048];
    let count = 1_000_000;
    for _ in 0..count {
        let words: Vec<_> = (0..random(9)).map(|_| argv[random(argv.len())]).collect();
        args(&words, false);
        let raw: String = (0..random(17))
            .map(|_| parts[random(parts.len())])
            .collect();
        let actual = ffi::cli_baselines(raw.as_bytes(), &mut dst).unwrap();
        assert_eq!(
            &dst[..actual as usize],
            baselines(Path::new(&raw)).as_os_str().as_encoded_bytes(),
            "{raw:?}"
        );
        let (v, flag) = importance(&raw);
        let actual = ffi::cli_fe_importance(raw.as_bytes(), &mut dst).unwrap();
        assert_eq!(
            &dst[..actual as usize],
            format!("{}{v}", flag as u8).as_bytes(),
            "{raw:?}"
        );
        let actual = ffi::cli_fe_css_value(raw.as_bytes(), &mut dst).unwrap();
        let expected = match value(&raw) {
            Ok((v, note)) => format!("{}{v}", note.is_some() as u8),
            Err(e) => format!("E{e}"),
        };
        assert_eq!(&dst[..actual as usize], expected.as_bytes(), "{raw:?}");
        let ctx: Vec<_> = (0..random(6))
            .map(|_| selectors[random(selectors.len())])
            .collect();
        let actual = ffi::cli_fe_scope(&packet(0, 0, &ctx), &mut dst).unwrap();
        let expected = match scope(&ctx.iter().map(|s| s.to_string()).collect::<Vec<_>>()) {
            Ok((dark, n)) => format!("{}{n}", dark as u8),
            Err(e) => format!("E{e}"),
        };
        assert_eq!(&dst[..actual as usize], expected.as_bytes(), "{ctx:?}");
    }
    println!("{count} inputs per argument parser, baseline path, CSS importance, value and scope");
}
