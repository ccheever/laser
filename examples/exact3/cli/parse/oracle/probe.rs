use crate as bridge;
use exact_cli::{spec, table};
use std::{path::Path, ptr};
#[path = "../../oracle/adapter/pack.rs"]
mod pack;
mod library {
    include!(concat!(env!("XCLI_BUILD"), "/abi/manual.rs"));
}
#[path = "adapter/parse.rs"]
mod parser;

mod original {
    use exact_cli::parse::CommandLine;
    use exact_op::Request;
    include!(concat!(env!("XCLI_BUILD"), "/ops_body.rs"));
}
mod adapted {
    use crate::parser::CommandLine;
    use exact_op::Request;
    include!(concat!(env!("XCLI_BUILD"), "/ops_adapter.rs"));
}

fn compare(g: &exact_cli::parse::Grammar, h: &parser::Grammar, args: &[String]) -> bool {
    let cwd = Path::new("probe-cwd");
    let want = exact_cli::parse::parse(g, args, cwd);
    let got = parser::parse(h, args, cwd);
    match (want, got) {
        (Ok((a, r)), Ok((b, t))) => {
            assert!(ptr::eq(a, b), "{args:?}");
            let (al, ai) = original::target_at(&r);
            let (bl, bi) = adapted::target_at(&t);
            assert_eq!((al.argv, al.text, ai), (bl.argv, bl.text, bi));
            let missing = original::session_unavailable(&r);
            let actual = adapted::session_unavailable(&t);
            assert_eq!(actual.findings, missing.findings);
            assert!(
                actual.result.is_null()
                    && actual.text.is_empty()
                    && actual.next.is_empty()
                    && actual.artifacts.is_empty()
            );
            assert_eq!(
                (r.verb, r.host, r.target, r.flags, r.args, r.argv, r.cwd),
                (t.verb, t.host, t.target, t.flags, t.args, t.argv, t.cwd),
                "{args:?}"
            );
            true
        }
        (Err(a), Err(b)) => {
            assert_eq!(a, b, "{args:?}");
            false
        }
        (a, b) => panic!("first mismatch {args:?}: {a:?} != {b:?}"),
    }
}
fn exercise(n: usize) {
    // Keep build products such as the ops executable out of file checks.
    std::fs::create_dir("probe-cwd").unwrap();
    let g = exact_cli::grammar();
    let h = parser::Grammar {
        ops: g.ops,
        hosts: g.hosts,
        global_flags: g.global_flags,
    };
    type Edit = (
        Vec<String>,
        Vec<String>,
        String,
        serde_json::Value,
        serde_json::Value,
        serde_json::Value,
        Vec<String>,
        Vec<String>,
    );
    let edits: Vec<Edit> = serde_json::from_str(include_str!("edited.json")).unwrap();
    for (args, argv, text, _, _, _, _, _) in edits {
        let mut a = exact_cli::parse::CommandLine::new(&args);
        let mut b = parser::CommandLine::new(&args);
        a.argv = argv.clone();
        b.argv = argv;
        a.text = text.clone();
        b.text = text;
        assert_eq!(a.token(1), b.token(1));
        assert_eq!(a.span(0, 2), b.span(0, 2));
        assert_eq!(a.end(), b.end());
        assert_eq!(a.without(&[1]), b.without(&[1]));
        assert_eq!(a.with(2, "界"), b.with(2, "界"));
        assert_eq!(
            exact_cli::parse::unknown_verb(&g, &a, 1),
            parser::unknown_verb(&h, &b, 1)
        );
    }
    let seed = 0x2310_9e37_14db_8159u64;
    let mut state = seed;
    let mut random = |bound: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state as usize) % bound
    };
    let symbols = [
        "",
        "--",
        "-",
        "-h",
        "--json",
        "--version",
        "--help",
        "--strict",
        "---",
        "---help",
        "--unknown",
        "--witihn",
        "--text",
        "--text=",
        "--text=--json",
        "--text=A=B",
        "--status",
        "--within",
        "--within=0",
        "--status=600",
        "--profile",
        "--file=missing",
        "web",
        "ios",
        "android",
        "macos",
        "x y",
        "λ\n💡",
        "e\u{301}",
        "\0",
        "-2",
        "+23",
        "9223372036854775808",
        "-9223372036854775808",
        "1",
        "0",
        "x",
        "help",
        "wait",
        "verison",
        "ops",
        "explain",
        "--foo=\0\n",
        "--jsn",
        "--strict=true",
        "--help=1",
    ];
    let mut passed = 0;
    for i in 0..n {
        let op = &g.ops[random(g.ops.len())];
        let mut args = vec![];
        if i % 4 != 0 {
            if i % 7 == 1 {
                args.push("--strict".to_string())
            }
            args.extend(op.verb.split(' ').map(String::from));
            if !op.hosts.is_empty() && i % 2 == 1 {
                args.push(op.hosts[random(op.hosts.len())].into())
            }
            if op.target.is_some() && i % 3 != 0 {
                args.push(symbols[random(symbols.len())].into())
            }
            for a in op.args {
                if random(4) == 1 {
                    continue;
                }
                let v = symbols[random(symbols.len())];
                match random(4) {
                    0 => args.push(format!("--{}={v}", a.name)),
                    1 if a.positional => args.push(v.into()),
                    _ => {
                        args.push(format!("--{}", a.name));
                        args.push(v.into())
                    }
                }
            }
        }
        for _ in 0..random(6) {
            args.push(symbols[random(symbols.len())].into())
        }
        if i % 251 == 0 {
            args.push(format!("\u{1}{}\u{7f}", "a".repeat(4096)))
        }
        if i % 257 == 0 {
            args.push(char::from((i % 128) as u8).to_string())
        }
        if compare(&g, &h, &args) {
            passed += 1
        }
        let words = [
            symbols[random(symbols.len())],
            symbols[random(symbols.len())],
        ];
        let w = symbols[random(symbols.len())];
        assert_eq!(
            parser::nearest(w, words),
            exact_cli::parse::nearest(w, words),
            "{w:?} {words:?}"
        );
        let line = parser::CommandLine::new(&args);
        let rust = exact_cli::parse::CommandLine::new(&args);
        let idx = random(line.argv.len());
        assert_eq!(line.token(idx), rust.token(idx), "{args:?} {idx}");
        assert_eq!(line.end(), rust.end(), "{args:?}");
        let id = exact_diag::ids::CLI_UNKNOWN_VERB;
        assert_eq!(
            parser::refusal(id, w.into(), line.token(idx)),
            exact_cli::parse::refusal(id, w.into(), rust.token(idx))
        );
        let help = (i % 2 == 0).then_some(w);
        assert_eq!(parser::help_fix(help), exact_cli::parse::help_fix(help));
        assert_eq!(line.with(idx, w), rust.with(idx, w), "{args:?}");
        assert_eq!(line.without(&[idx]), rust.without(&[idx]), "{args:?}");
        assert_eq!(
            line.target_at(w),
            (2..rust.argv.len())
                .rfind(|&i| rust.argv[i] == w)
                .unwrap_or(rust.argv.len() - 1)
        );
    }
    println!(
        "{}",
        serde_json::json!({"seed":seed.to_string(),"cases":n,"accepted":passed,"refused":n-passed})
    );
}
fn main() {
    exercise(std::env::args().nth(1).unwrap().parse().unwrap())
}
