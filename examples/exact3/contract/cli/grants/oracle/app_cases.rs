use contract::CompileError;
use contract_syntax::{File, ModuleDecl, ModuleKind, Span};
use contract_types::strings::Strings;
use std::fs;
use std::path::Path;
use std::sync::OnceLock;
#[path = "app_link.rs"]
mod cli_k;
mod original;
mod ported;
mod reference;
include!("inputs.rs");

static BYPASS: OnceLock<String> = OnceLock::new();
fn skip(name: &str) -> bool {
    BYPASS.get().is_some_and(|s| s == name)
}

fn module(name: &str, sub: &str) -> ModuleDecl {
    ModuleDecl {
        name: name.into(),
        declared: "example".into(),
        extension: "access".into(),
        package: "@exact/example".into(),
        kind: ModuleKind::Source,
        options: vec![],
        words: vec![],
        answers: None,
        args: vec![],
        raised: String::new(),
        hold: 0,
        budget: 0,
        handler: None,
        live: false,
        request: String::new(),
        sync: None,
        data_only: false,
        imported: false,
        view_only: false,
        substitute: sub.into(),
        span: Span::at(1, 0, 0, 0),
    }
}

fn fixture() -> std::path::PathBuf {
    let dir = std::env::current_dir()
        .unwrap()
        .join(format!("grant-app-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("app.json"), "{}").unwrap();
    dir
}

fn control(which: String) {
    BYPASS.set(which.clone()).unwrap();
    let dir = fixture();
    fs::write(
        dir.join("app.ts"),
        "export const grants='secret.keep alpha';",
    )
    .unwrap();
    let file = contract_syntax::parse(RESOURCE).unwrap();
    // Two different child imports make the winning path observable
    // independently of the order in which the host listed the entries.
    if matches!(
        which.as_str(),
        "control" | "skip_path" | "replace_path" | "skip_order" | "replace_order"
    ) {
        fs::write(
            dir.join("package.json"),
            r#"{"dependencies":{"@exact/child-process":"1"}}"#,
        )
        .unwrap();
        for name in ["z.ts", "a.ts"] {
            fs::write(
                dir.join(name),
                "import { spawn } from '@exact/child-process';",
            )
            .unwrap();
        }
        let expected = original::check(&file, &dir, None);
        assert!(
            expected
                .iter()
                .any(|e| e.file.as_deref() == Some(dir.join("a.ts").as_path()))
        );
        let actual = ported::check(&file, &dir, None);
        for name in ["a.ts", "z.ts", "package.json"] {
            fs::remove_file(dir.join(name)).unwrap();
        }
        if actual != expected {
            fs::remove_dir_all(&dir).unwrap();
            println!("mismatch sources");
            std::process::exit(7)
        }
    }
    let kept = original::kept_names(&dir);
    let diagnostics = original::check(&file, &dir, None);
    let span = original::source_use(&file, "exactMIDI", true);
    assert!(!kept.is_empty() && !diagnostics.is_empty() && span.is_some());
    let nested = contract_syntax::parse(&app(
        "if true\n      requestMIDIAccess()\n    requestMIDIAccess()",
        "column",
    ))
    .unwrap();
    let first = original::source_use(&nested, "requestMIDIAccess", true);
    assert!(first.is_some());
    let wrong = if ported::kept_names(&dir) != kept {
        Some("kept_names")
    } else if ported::check(&file, &dir, None) != diagnostics {
        Some("check")
    } else if ported::source_use(&file, "exactMIDI", true) != span {
        Some("source_use")
    } else if ported::source_use(&nested, "requestMIDIAccess", true) != first {
        Some("nested")
    } else {
        None
    };
    fs::remove_dir_all(&dir).unwrap();
    if let Some(name) = wrong {
        println!("mismatch {name}");
        std::process::exit(7)
    }
}

fn compare(file: &File, dir: &Path, strings: Option<&Strings>) -> usize {
    let expected = original::check(file, dir, strings);
    assert_eq!(
        expected,
        ported::check(file, dir, strings),
        "{file:?} {dir:?}"
    );
    expected.len()
}

fn filesystem() {
    let dir = fixture();
    let mut cases = 0;
    let mut messages = 0;
    let mut tables = Vec::new();
    for keys in [
        vec![],
        vec!["purpose.midi"],
        vec!["key"],
        vec!["key", "purpose.midi"],
    ] {
        let mut t = Strings {
            base: "de-CH".into(),
            ..Default::default()
        };
        t.tables.insert(
            t.base.clone(),
            keys.iter()
                .map(|k| (k.to_string(), "text".into()))
                .collect(),
        );
        for locale in ["de", "de-CH-extra", "en"] {
            t.tables
                .entry(locale.into())
                .or_default()
                .insert("purpose.midi".into(), "other".into());
        }
        tables.push(t);
    }
    let mut files = vec![
        contract_syntax::parse(RESOURCE).unwrap(),
        contract_syntax::parse(&RESOURCE.replace("state", "sent")).unwrap(),
    ];
    for cmd in [
        "requestMIDIAccess()",
        "sendMIDI(out, [144, 60, 100])",
        "sendMIDI(\"\", [1])",
        "if true\n      requestMIDIAccess()",
        "sendMIDI(\"\", [1])\n    requestMIDIAccess()",
    ] {
        files.push(contract_syntax::parse(&app(cmd, "column")).unwrap());
    }
    for line in [
        "device.camera",
        "device.unknown",
        "auth.passkey",
        "browser.automation",
        "payment.google-pay",
        "",
    ] {
        let mut file = files[0].clone();
        let sub =
            serde_json::json!({"grants":["device.camera"],"nameGrants":["auth.passkey",line,3]})
                .to_string();
        file.modules.push(module("unused", &sub));
        file.modules.push(module("exactMIDI", &sub));
        file.modules.push(module("exactMIDI", &sub));
        file.modules.push(module(
            "exactMIDI",
            r#"{"grants":["device.camera"],"nameGrants":[]}"#,
        ));
        file.modules.push(module(
            "exactMIDI",
            r#"{"grants":["device.microphone"],"nameGrants":null}"#,
        ));
        files.push(file);
    }
    for f in &files {
        for name in ["exactMIDI", "requestMIDIAccess", "sendMIDI", "unused", ""] {
            for commands in [true, false] {
                assert_eq!(
                    original::source_use(f, name, commands),
                    ported::source_use(f, name, commands)
                );
                cases += 1;
            }
        }
    }
    for path in [
        "node_modules",
        "target",
        "dist",
        "assets",
        "strings",
        ".hidden",
        "a/b/c/d/e/f/g",
    ] {
        fs::create_dir_all(dir.join(path)).unwrap();
        fs::write(dir.join(path).join("invalid.rs"), [255]).unwrap();
    }
    fs::write(dir.join("skip.d.ts"), [255]).unwrap();
    fs::write(dir.join(".ignore.rs"), [255]).unwrap();
    fs::write(dir.join("a/b/c/d/e/f/data.ts"), "export {};").unwrap();
    for (i, s) in [
        "",
        "device.midi purpose.midi",
        "device.midi missing",
        "device.midi key",
        "device.midi",
        "device.midi missing\\ndevice.midi key",
        "device.camera target",
        "auth.passkey example",
        "secret.keep value",
        "process.spawn path:tar",
        "device.midi key.",
        "device.midi ".trim_end(),
        "unknown",
        "device.midi é",
        "secret.keep a\\nsecret.keep b",
    ]
    .iter()
    .enumerate()
    {
        fs::write(dir.join("app.ts"), format!("export const grants='{s}';")).unwrap();
        assert_eq!(
            original::kept_names(&dir),
            ported::kept_names(&dir),
            "{s:?}"
        );
        cases += 1;
        for f in &files {
            for t in std::iter::once(None).chain(tables.iter().map(Some)) {
                messages += compare(f, &dir, t);
                cases += 1;
            }
        }
        if i == 0 {
            fs::write(
                dir.join("package.json"),
                r#"{"devDependencies":{"@exact/child-process":null}}"#,
            )
            .unwrap();
            fs::write(
                dir.join("a-x.ts"),
                "import { spawn } from '@exact/child-process';",
            )
            .unwrap();
            fs::write(
                dir.join("a/read.ts"),
                "// data\nimport { execPath, execFile } from '@exact/child-process';",
            )
            .unwrap();
        }
    }
    fs::remove_file(dir.join("app.ts")).unwrap();
    fs::create_dir_all(dir.join("data/src")).unwrap();
    fs::write(dir.join("data/Cargo.toml"), "").unwrap();
    for text in [
        "",
        "fn grants() -> &'static str { \"secret.keep ok\" }",
        "fn grants() -> &'static str { \"secret.keep bad key\" }",
        "#\u{200e}[cfg(test)]\nfn grants(&self)->&str{\"secret.keep bad\"}",
        "fn grants(&self)->&str{\"secret.keep a\"}\nfn grants(&self)->&str{\"secret.keep b\"}",
        "r#raw",
        "/*",
        "fn grants(&self)->&str{\"device.midi key\"}",
    ] {
        fs::write(dir.join("data/src/lib.rs"), text).unwrap();
        assert_eq!(
            original::kept_names(&dir),
            ported::kept_names(&dir),
            "{text:?}"
        );
        messages += compare(&files[0], &dir, None);
        cases += 2;
    }
    fs::write(dir.join("bad.ts"), [255]).unwrap();
    messages += compare(&files[0], &dir, None);
    cases += 1;
    fs::remove_file(dir.join("app.json")).unwrap();
    messages += compare(&files[0], &dir, None);
    cases += 1;
    fs::remove_dir_all(&dir).unwrap();
    println!("filesystem comparisons {cases} warnings {messages}");
}

struct Rng(u32);
impl Rng {
    fn choose(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as usize) % n
    }
    fn pick<'a>(&mut self, values: &[&'a str]) -> &'a str {
        values[self.choose(values.len())]
    }
}

fn imported(s: &str) -> u64 {
    let Some(at) = s.find("@exact/child-process") else {
        return 0;
    };
    let section = &s[s[..at].rfind("import").unwrap_or(0)..at];
    for (i, key) in ["spawn", "execFile", "execPath"].iter().enumerate() {
        if section
            .split(|c: char| !c.is_alphanumeric() && c != '_')
            .any(|w| w == *key)
        {
            return (((s[..at].matches('\n').count() + 1) as u64) << 32) | (i as u64 + 1);
        }
    }
    0
}

fn configuration(src: &[u8]) -> (bool, Vec<String>) {
    let value: serde_json::Value = std::str::from_utf8(src)
        .ok()
        .and_then(|s| serde_json::from_str(s).ok())
        .unwrap_or_default();
    let dep = ["dependencies", "devDependencies"]
        .iter()
        .any(|&key| value[key].get("@exact/child-process").is_some());
    let lines = value["nameGrants"]
        .as_array()
        .or_else(|| value["grants"].as_array());
    (
        dep,
        lines
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect(),
    )
}

fn selected(raw: &str, ts: bool) -> Vec<String> {
    let Some(s) = reference::decode_grant(raw, ts) else {
        return vec![];
    };
    exact_data_seam::grants::parse(&s)
        .map(|g| g.secrets().map(str::to_owned).collect())
        .unwrap_or_default()
}

fn generated() {
    let seed = 0xfc1da8e2;
    let mut r = Rng(seed);
    let mut hits = [0; 5];
    let mut rows = vec![0; 1536];
    let mut buf = vec![0; 256];
    let mut ranges = vec![0; 512];
    let mut link = vec![0; 5120];
    let mut t = vec![0; 5120];
    let mut tmp = vec![0; 5120];
    let mut why = vec![0; 5120];
    let mut dst = vec![0; 5120];
    let mut cases = 0;
    for i in 0..1_000_000 {
        let target = r.pick(&[
            "null",
            "true",
            "{}",
            "{\"@exact/child-process\":null}",
            "{\"@exact/child-process\":\"1\"}",
            "1.2e777",
            "[]",
        ]);
        let prop = r.pick(&[
            "dependencies",
            "devDependencies",
            "dependencies2",
            "depe\\u006edencies",
        ]);
        let own = r.pick(&[
            "[]",
            "[null,12,{},\"x\"]",
            "false",
            "null",
            "1",
            "[\"α\",\"\",\"a\\n\"]",
            "[0.0]",
            "[\"\\ud800\"]",
            "{}",
        ]);
        let extra = r.pick(&[
            "",
            ",\"grants\":[\"override\"]",
            ",\"nameGrants\":0",
            ",\"dependencies\":null",
            " ,",
            "",
        ]);
        let mut s = format!(
            "{{\"{prop}\":{target},\"grants\":[\"key{i}\",null],\"nameGrants\":{own}{extra}}}"
        )
        .into_bytes();
        match r.choose(9) {
            0 => {
                let k = r.choose(s.len());
                s[k] = r.choose(256) as u8;
            }
            1 => {
                s.truncate(r.choose(s.len()));
            }
            2 => {
                s.push(255);
            }
            3 if i % 271 == 0 => {
                let n = 125 + r.choose(5);
                s = format!("{}0{}", "[".repeat(n), "]".repeat(n)).into_bytes();
            }
            _ => {}
        }
        buf.resize(256.max(s.len()), 0);
        rows.resize(6 * (s.len() + 1), 0);
        let (dep, expected) = configuration(&s);
        let flag = cli_k::cli_grant_metadata(&s, true, &mut rows, &mut buf, &mut ranges).unwrap();
        assert_eq!(flag, dep as i64, "{i} {s:?}");
        let n = cli_k::cli_grant_metadata(&s, false, &mut rows, &mut buf, &mut ranges).unwrap();
        assert!(n >= 0, "{i} {s:?}");
        let actual: Vec<_> = ranges[..n as usize]
            .chunks_exact(2)
            .map(|pair| std::str::from_utf8(&buf[pair[0] as usize..pair[1] as usize]).unwrap())
            .collect();
        assert_eq!(actual, expected, "{i} {s:?}");
        hits[0] += dep as usize;
        hits[1] += (!expected.is_empty()) as usize;
        hits[2] += std::str::from_utf8(&s).is_err() as usize;
        let mut text = String::new();
        for _ in 0..r.choose(10) + 1 {
            text.push_str(r.pick(&[
                "import",
                "import\n",
                "🎹",
                "_",
                "{",
                "}",
                "α",
                "spawn",
                "execFile",
                "execPath",
                "/*",
                "\n",
                " ",
                "$",
                "123",
                "@exact/child-process",
                "import { spawn } ",
                "execFile as x",
            ]));
        }
        if r.choose(3) > 0 {
            text.push_str(" from '@exact/child-process'");
        }
        let ans = imported(&text);
        assert_eq!(
            cli_k::cli_child_import(text.as_bytes()).unwrap(),
            ans,
            "{i} {text:?}"
        );
        hits[3] += (ans != 0) as usize;
        let ts = r.choose(2) == 0;
        let mut spec = String::new();
        for _ in 0..=r.choose(3) {
            let piece = r.pick(&[
                "secret.keep a",
                "secret.keep β",
                "secret.keep abc_123",
                "secret.keep a b",
                "secret.keep k",
                "",
                "net.fetch https://x.test/",
                "# comment",
                "device.midi purpose.midi",
                "device.camera",
                "secret.keep ",
                "env.launch A",
                "secret.keep   b",
                "secret.keep bad/",
                "secret.keep \\x61",
                "secret.keep \\u{61}",
                "secret.keep a",
                "doc.keep",
                "browser.automation",
                "secret.keep c",
                "unknown",
                "secret.keep a",
            ]);
            spec.push_str(piece);
            spec.push_str(r.pick(&["\n", "\\n", "\\r\\n", "\r\n", "\u{2003}", " ", ""]));
        }
        let expected = selected(&spec, ts);
        let n = cli_k::cli_kept_names(
            spec.as_bytes(),
            &[0, spec.len() as u32, 0, 1],
            ts,
            &mut buf,
            &mut ranges,
            &mut link,
            &mut t,
            &mut tmp,
            &mut why,
            &mut dst,
        )
        .unwrap();
        assert!(n >= 0, "{i} {spec:?}");
        let actual: Vec<_> = ranges[..n as usize]
            .chunks_exact(2)
            .map(|pair| std::str::from_utf8(&buf[pair[0] as usize..pair[1] as usize]).unwrap())
            .collect();
        assert_eq!(actual, expected, "{i} {spec:?} {ts}");
        hits[4] += (!actual.is_empty()) as usize;
        cases += 1;
    }
    println!(
        "seed {seed:08x} applications {cases} dependencies {} lists {} invalid {} imports {} kept {}",
        hits[0], hits[1], hits[2], hits[3], hits[4]
    );
}

include!("app_vectors.rs");
include!("entries_cases.rs");
include!("account_cases.rs");
fn capacities() {
    let max = u32::MAX as usize;
    let mut checked = 0;
    for (width, prefix) in [
        (1, 0),
        (1, 1),
        (2, 0),
        (2, 4),
        (3, 3),
        (6, 6),
        (8, 0),
        (16, 1024),
    ] {
        let bound = (max - prefix) / width;
        for items in [
            0,
            1,
            bound - 1,
            bound,
            bound.saturating_add(1),
            max,
            usize::MAX,
        ] {
            let expected = ((items as u128 * width as u128) + prefix as u128).min(max as u128);
            assert_eq!(ported::capacity(items, width, prefix) as u128, expected);
            checked += 1;
        }
    }
    println!("capacity comparisons {checked}");
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("vectors") => vectors(),
        Some("accounts") => accounts(),
        Some("capacities") => capacities(),
        Some("entries") => file_sweep(),
        Some("generated") => generated(),
        Some(name) => control(name.to_owned()),
        None => filesystem(),
    }
}
