use exact_governs::{answer, checks::Workspace, cli, copied, discover, record::Record, tree};
use exact_op::Request;
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

struct Fixture {
    dir: PathBuf,
    files: Value,
}
impl Fixture {
    fn new(files: &[(&str, &str)]) -> Self {
        let dir = std::env::temp_dir().join(format!("gv-oracle-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let mut f = Self {
            dir,
            files: json!({}),
        };
        for &(name, text) in files {
            f.add(name, text);
        }
        f
    }
    fn add(&mut self, path: &str, text: &str) {
        let dest = self.dir.join(path);
        fs::create_dir_all(dest.parent().unwrap()).unwrap();
        fs::write(dest, text).unwrap();
        self.files[path] = json!(text);
    }
    fn emit(&self, op: u32, arg: Value, answer: Value) {
        println!(
            "{}",
            json!(["trace",{"files":self.files,"ops":[[op,arg]]},answer])
        );
    }
    fn listing(&self, rel: &str) {
        let files = tree::files(&self.dir, rel);
        self.emit(
            5,
            json!(rel),
            json!({"files":files.files,"source":files.source}),
        );
    }
    fn run(&self, target: &str) {
        let request = Request {
            verb: "governs",
            host: None,
            target: Some(target.into()),
            flags: Default::default(),
            args: Default::default(),
            argv: vec![],
            cwd: self.dir.clone(),
        };
        let out = cli::run(&request);
        self.emit(
            20,
            json!(["/repo", target]),
            json!({"result":out.result,"text":out.text,"findings":out.findings}),
        );
    }
    fn copies(&self) {
        let (rows, errors) = copied::read_copies(&self.dir);
        let rows:Vec<_>=rows.iter().map(|r|json!({"file":r.file,"path":r.path,"from":r.from,"oracle":r.oracle,"check":r.check,"gate":r.gate})).collect();
        let errors: Vec<_> = errors
            .iter()
            .map(|e| json!({"file":e.file,"message":e.message}))
            .collect();
        self.emit(9, json!(null), json!([rows, errors]));
    }
    fn owner(&self, path: &str) {
        let result = match copied::owner(&self.dir, path) {
            copied::Owner::Absent => json!({"map":"absent"}),
            copied::Owner::Entry(x) => json!({"map":"owners.toml","entry":x}),
            copied::Owner::Malformed(m) => {
                json!({"map":"malformed","error":{"file":m.file,"message":m.message}})
            }
        };
        self.emit(10, json!(path), result);
    }
    fn targets(&self) {
        self.emit(12, json!("/repo"), target_data(&discover::targets(&self.dir).unwrap()));
    }
    /// `discover::targets` where the manifest may be refused.
    fn targets_or_error(&self) {
        match discover::targets(&self.dir) {
            Ok(_) => self.targets(),
            Err(e) => self.emit(12, json!("/repo"), json!(e.replace(&*self.dir.to_string_lossy(), "/repo"))),
        }
    }
    fn add_bytes(&mut self, path: &str, bytes: &[u8]) {
        let dest = self.dir.join(path);
        fs::create_dir_all(dest.parent().unwrap()).unwrap();
        fs::write(dest, bytes).unwrap();
        self.files[path] = json!(bytes);
    }
}
fn target_data(targets: &[discover::Target]) -> Value {
    let data:Vec<_>=targets.iter().map(|t|{
        let tests:Vec<_>=t.tests.iter().map(|v|json!({"name":v.name,"ignored":v.ignored})).collect();
        json!({"kind":format!("{:?}",t.kind).to_lowercase(),"name":t.name,"harness":t.harness,"tests":tests})
    }).collect();
    json!(data)
}
/// Runs `f` with the fixture as the working directory, so that Rust is
/// given the same relative paths as K (the runners serve a relative path
/// from the fixture).
fn inside<T>(dir: &Path, f: impl FnOnce() -> T) -> T {
    let back = std::env::current_dir().unwrap();
    std::env::set_current_dir(dir).unwrap();
    let out = f();
    std::env::set_current_dir(back).unwrap();
    out
}
/// Workspace::read's private package map, as K publishes it for op 15:
/// each name and its directory from the fixture's root; or its error.
fn packages(dir: &Path, root: &str) -> Value {
    let prefix = format!("{}/", dir.display());
    match crate::stock_checks::oracle_packages(&dir.join(root)) {
        Ok(list) => Value::Object(
            list.into_iter()
                .map(|(k, v)| (k, json!(v.to_string_lossy().replacen(&prefix, "", 1))))
                .collect(),
        ),
        Err(e) => json!(e),
    }
}
/// A trace whose every op's answer is Rust's: `[op, arg, answer]`, after
/// op 15 reads the workspace at `root`.
fn ws_trace(dir: &Path, files: &Value, root: &str, steps: &[(u32, Value, Value)]) {
    let mut ops = vec![json!([15, root])];
    let mut answers = vec![packages(dir, root)];
    for (op, arg, answer) in steps {
        ops.push(json!([op, arg]));
        answers.push(answer.clone());
    }
    println!("{}", json!(["trace", {"files": files, "ops": ops, "each": true}, answers]));
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.dir).unwrap()
    }
}

pub fn harvest() {
    use exact_governs::record::Status;
    for (tag, word) in [
        Status::Holds.word(),
        Status::Fails.word(),
        Status::Unmeasured.word(),
        tree::Kind::File.word(),
        tree::Kind::Directory.word(),
        tree::Kind::Absent.word(),
        tree::Source::Git.word(),
        tree::Source::Walk.word(),
    ]
    .into_iter()
    .enumerate()
    {
        println!("{}", json!([22, tag, word]));
    }
    println!("{}", json!(["trace", {"files": {}, "ops": [[22, 0], [22, 1]], "each": true}, [Status::Holds.word(), Status::Fails.word()]]));

    for (cwd, arg) in [
        ("/r/repo", "kernel/src/"),
        ("/r/repo/cli", "../kernel/./x"),
        ("/r/repo/cli", ".."),
        ("/r/repo", "/r/repo/llp"),
        ("/r/repo", "../other"),
        ("/r/repo", "/elsewhere"),
    ] {
        println!(
            "{}",
            json!([
                3,
                ["/r/repo", cwd, arg],
                tree::relative(Path::new("/r/repo"), Path::new(cwd), arg)
            ])
        );
    }
    {
        let mut f = Fixture::new(&[
            (".gitignore", "build/\n/cli/*.tmp\n*.bak\nbad?\nskipme\n"),
            ("cli/.config", "a tracked dot-file\n"),
            ("cli/a.rs", ""),
            ("cli/new.rs", ""),
            ("cli/x.tmp", ""),
            ("cli/a.bak", ""),
            ("skipme", ""),
            ("build/out.rs", ""),
        ]);
        f.listing("cli");
        f.listing("");
        for rel in ["cli/a.rs", "cli", "missing"] {
            f.emit(8, json!(rel), json!(tree::Kind::of(&f.dir, rel).word()));
        }
        for args in [
            &["init", "-q"][..],
            &["add", ".gitignore", "cli/.config", "cli/a.rs"],
        ] {
            assert!(Command::new("git")
                .current_dir(&f.dir)
                .args(args)
                .status()
                .unwrap()
                .success())
        }
        f.files[".git"] = json!(true);
        for rel in ["cli", "build", "build/out.rs"] {
            let raw = Command::new("git")
                .current_dir(&f.dir)
                .args([
                    "--literal-pathspecs",
                    "ls-files",
                    "-z",
                    "--cached",
                    "--others",
                    "--exclude-standard",
                    "--",
                    rel,
                ])
                .output()
                .unwrap();
            f.files[".git"] = json!(String::from_utf8(raw.stdout).unwrap());
            f.listing(rel);
        }
    }
    {
        let mut f = Fixture::new(&[]);
        f.copies();
        f.owner("x");
        fs::create_dir_all(f.dir.join("copied/dir.toml")).unwrap();
        fs::create_dir(f.dir.join("owners.toml")).unwrap();
        f.files["copied/dir.toml"] = json!(null);
        f.files["owners.toml"] = json!(null);
        let bad = b"[[copy]]\npath = \"\xff\"\n";
        fs::write(f.dir.join("copied/bytes.toml"), bad).unwrap();
        f.files["copied/bytes.toml"] = json!(bad.as_slice());
        f.copies();
        f.owner("x");
        fs::remove_dir_all(f.dir.join("copied")).unwrap();
        f.files = json!({});
        f.add("copied", "");
        f.copies();
    }
    {
        let f = Fixture::new(&[
            ("src/lib.rs", "// LLP 0042 D1\n"),
            ("vendor/other/src/lib.rs", "// LLP 0042 D1\n"),
        ]);
        let files = vec![
            "src/lib.rs".to_string(),
            "vendor/other/src/lib.rs".to_string(),
        ];
        let (known, unknown) = answer::decisions(&f.dir, &Record::default(), &files);
        let sites: Vec<_> = unknown
            .iter()
            .map(|u| json!({"number":u.number,"sites":u.sites}))
            .collect();
        f.emit(102, json!([[], {}, files]), json!([known, sites]));
    }
    {
        let f = Fixture::new(include!(concat!(
            env!("WORK_DIR"),
            "/discovery_inputs.rs"
        )));
        f.targets();
    }
    {
        let f=Fixture::new(&[("Cargo.toml","[package]\nname='my-pkg'\n[[test]]\nname='it'\nharness=false\n"),
            ("src/lib.rs","fn f<'a>(x: &'a str) { let c = '}'; let r = r#\"}\"#; }\n#[path = \"x/y.rs\"] mod named;"),
            ("src/x/y.rs","#[test] fn r#await() {}"),("tests/it.rs","#[test] fn ignored_harness() {}")]);
        f.targets();
    }
    {
        let f = Fixture::new(&[
            ("Cargo.toml", "[package]\nname='uni'\n"),
            (
                "src/lib.rs",
                "/* outer /* inner */ outer */\n#[test] fn caf\u{e9}_\u{0662}\u{00a7}() { let _ = b'x'; }\n#[test] \u{00a7} fn blocked() {}\n#[test] fn r#b() { let _ = r#b\"x\"; }\nmod inner { #[test] fn inside() {} }\n#[test] pub(crate) fn after_mod() {}\n",
            ),
        ]);
        f.targets();
    }
    {
        let f = Fixture::new(&[]);
        let err = discover::targets(&f.dir).unwrap_err().replace(&format!("{}/", f.dir.display()), "");
        f.emit(12, json!(""), json!(err));
    }
    {
        let f=Fixture::new(&[("Cargo.toml","[workspace]\nmembers=['p']\n"),("p/Cargo.toml","[package]\nname='p'\n"),("p/src/lib.rs","#[test]\nfn acceptance() {}\nmod trial {#[test] fn comparison() {}}\nmod layout_equality {#[test] #[ignore] fn slow() {}}"),("p/src/main.rs","fn main() {}"),("p/tests/it.rs","#[test] fn name() {}")]);
        let ws = Workspace::read(&f.dir).unwrap();
        for name in ["p", "other"] {
            let path = ws.package(name).map(|p| p.strip_prefix(&f.dir).unwrap());
            ws_trace(&f.dir, &f.files, "", &[(106, json!(name), json!(path))]);
        }
        let cmd = "cargo test -p p acceptance";
        let first = ws.resolve_piece(cmd).err();
        ws_trace(&f.dir, &f.files, "", &[(105, json!(cmd), json!(first)), (105, json!(cmd), json!(ws.resolve_piece(cmd).err()))]);
        let nested = "cargo test --manifest-path p/Cargo.toml";
        let a = ws.resolve_piece(cmd).err();
        let n = ws.resolve_piece(nested).err();
        ws_trace(&f.dir, &f.files, "", &[(105, json!(cmd), json!(a)), (105, json!(nested), json!(n)), (105, json!(cmd), json!(ws.resolve_piece(cmd).err()))]);
        let mut commands = vec!["cargo test -p p".to_string()];
        let checks = include_str!(concat!(
            env!("RUST_TREE"),
            "/cli/governs/src/checks.rs"
        ));
        for line in checks
            .lines()
            .filter(|l| l.contains("sel(\"") || l.contains("command(\"test --test"))
        {
            commands.push(
                line.split('"')
                    .nth(1)
                    .unwrap()
                    .replacen("test ", "cargo test -p p ", 1),
            );
        }
        commands.extend(
            [
                "cargo test -p p absent",
                "echo success",
                "cargo run -p p --bin absent",
                "cargo run -p p --bin p",
                "cargo test -p p --no-run",
                "cargo test -p p --test none",
                "cargo test -p p --lib",
                "cargo test -p z",
                "cargo test -p",
                "cargo test",
                "cargo test -p p && cargo test -p q",
                "cargo test --manifest-path p/Cargo.toml",
                "cargo test -p p -- --list",
                "cargo test -p p ; true",
            ]
            .map(String::from),
        );
        for cmd in commands {
            let piece = !cmd.contains("&&");
            let result = if piece {
                ws.resolve_piece(&cmd)
            } else {
                ws.resolve(&cmd)
            };
            ws_trace(&f.dir, &f.files, "", &[(if piece { 105 } else { 104 }, json!(cmd), json!(result.err()))]);
        }
    }
    for id in ["malformed", "no-record", "ungoverned", "unknown-llp"] {
        let root =
            Path::new(env!("RUST_TREE")).join(format!("diag/fixtures/governs.{id}/input"));
        let mut f = Fixture::new(&[]);
        let mut pending = vec![root.clone()];
        while let Some(dir) = pending.pop() {
            for entry in fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    pending.push(path)
                } else {
                    f.add(
                        path.strip_prefix(&root).unwrap().to_str().unwrap(),
                        &fs::read_to_string(path.clone()).unwrap(),
                    )
                }
            }
        }
        f.run(
            f.files["command"]
                .as_str()
                .unwrap()
                .split_whitespace()
                .last()
                .unwrap(),
        );
    }
    {
        let f=Fixture::new(&[("llp/1000-x.rfc.md","# LLP 1000: First\n**Type:** RFC\n**Status:** Draft\n**Governs:** `src/`\n## Properties\n| Id | Statement | Check | Status |\n|---|---|---|---|\n| `1000/a` | Measure | `cargo test -p x one` | fails |\n| `1000/b` | Long | `cargo test -p x two` | holds |\n| `1000/c` | Wait | `cargo test -p x three` | unmeasured |\n| `1000/d` | Read | `cargo test -p x four` | holds |\n"),
        ("llp/2000-x.rfc.md","# LLP 2000: Second\n**Type:** RFC\n**Status:** Stub\n**Governs:** `src/lib.rs`\n"),
        ("src/lib.rs","é LLP 1000 §2, 2000 D1 and 9000. LLP 1000 §2. LLP 9000. LLP 1000 and foo."),
        ("copied/note.txt","ignored"),
        ("copied/a.toml","# leading comment\n[[copy]]\npath='src'\nfrom='x'\noracle='o'\ncheck='cargo test -p x one'\ngate=true\nratio=1.5\n"),
        ("copied/b.toml","copy = 'not-a-seq'\n"),
        ("copied/z.toml","[[copy]]\npath='other'\n"),
        ("owners.toml","[[group.owner]]\npath='src/'\nname='a'\n[[group.owner]]\npaths=['src/lib.rs']\nname='b'\n")]);
        f.copies();
        f.owner("src/lib.rs");
        f.owner("src");
        f.owner("other");
        for path in [
            "src",
            "src/lib.rs",
            "tools/x/y.rs",
            "Makefile",
            "../outside",
            ".",
        ] {
            f.run(path)
        }
    }
    // Found by the differential fuzzer (oracle/fuzz.rs): serde's Unexpected
    // text, its visiting order, lazy number conversion, toml's own syntax
    // messages, a package name that is not a string, and a manifest that is
    // not UTF-8.
    for text in [
        "[[copy]]\npath='a'\nfrom='b'\noracle='c'\ncheck=-0.5\ngate=true\n",
        "[[copy]]\npath='a'\nfrom='b'\noracle='c'\ncheck=1e300\ngate=true\n",
        "[[copy]]\npath='a'\nfrom='b'\noracle='c'\ncheck=7\ngate='a\\tb\\u007f\\u0301\"'\n",
        "[[copy]]\npath=\"q\\\"\\t\\u00e9\\u200b\"\nfrom='b'\noracle='c'\ncheck='d'\ngate=\"x\\\\\"\n",
        "[[copy]]\ngate=1\npath=[1]\n",
        "[[copy]]\npath='a'\nfrom='b'\noracle='c'\ncheck=1_a000\ngate=true\n",
        "[[other]]\nx=1_a000\n[[copy]]\npath=1\n",
        "[copy]\npath='a'\nexta=1_000f\n",
        "copy=[1]\n",
        "copy=99999999999999999999\n",
        "[[copy]]\npath = \n",
        "a = [1,,2]\n",
        "\"unclosed = 1\n",
        "[[copy]]\npath='a'\npath='b'\n",
        "[[copy]]\nwhen=2026-12-15\npath=2026-12-15T01:02:03Z\n",
        // Found by kmutate: escapes in serde's `{:?}`, an array reached first,
        // and integers on each side of u64, i128 and u128 in a typed field
        // and in a skipped one.
        "[[copy]]\npath=[1]\n",
        "[[copy]]\npath='a'\nfrom='b'\noracle='c'\ncheck='d'\ngate=\"a\\tb\"\n",
        "[[copy]]\ngate=\"\\u007f\\u0301\\u200b\\u0000\\r\\n\\\\ \\\" '\"\n",
        "[[copy]]\ncheck=18446744073709551615\n",
        "[[copy]]\ncheck=0xffff_ffff_ffff_ffff\n",
        "[[copy]]\ncheck=18_446_744_073_709_551_615\n",
        "[[copy]]\ncheck=0o1777777777777777777777\n",
        "[[copy]]\ncheck=0b1111111111111111111111111111111111111111111111111111111111111111\n",
        "[[copy]]\ncheck=+9223372036854775808\n",
        "[[copy]]\ncheck=-9223372036854775809\n",
        "[[copy]]\ncheck=340282366920938463463374607431768211455\n",
        "[[copy]]\ncheck=340282366920938463463374607431768211456\n",
        "[[copy]]\nx=18446744073709551615\ny=-9223372036854775809\npath='a'\n",
        "[[copy]]\nx=340282366920938463463374607431768211456\n",
        "copy=18446744073709551616\n",
        "copy=[18446744073709551615]\n",
    ] {
        let f = Fixture::new(&[("copied/a.toml", text)]);
        f.copies();
    }
    for text in [
        "[team]\npath='src/'\nn=1_a000\n",
        "[team\npath='src/'\n",
        "a.b = 1\na = 2\n",
        "[team]\npaths=['src/']\nratio=1e400\n",
        "[team]\npath='src/'\nwhen=1979-05-27T07:32:00.999999-07:00\nlocal=1979-05-27T07:32:00\nd=1979-05-27\nt=07:32:00.5\nratio=1.5\nbig=1.797691348623159e308\nneg=-0.0\nhuge=inf\n",
        "[team]\npath='src/'\nwhen=1979-05-27T07:32:00+05:30\nz=1979-05-27T07:32:00Z\nfrac=1979-05-27 07:32:00.000001\n",
    ] {
        let f = Fixture::new(&[("owners.toml", text)]);
        f.owner("src/lib.rs");
    }
    for manifest in ["[package]\nname = 5\n", "[package]\nname = \"p\"\n[[bin]]\nname = 1\n[lib]\npath = 2\n", "[package\nname='p'\n"] {
        let f = Fixture::new(&[("Cargo.toml", manifest), ("src/lib.rs", "#[test] fn a() {}\n")]);
        f.targets_or_error();
    }
    {
        let mut f = Fixture::new(&[("src/lib.rs", "#[test] fn a() {}\n")]);
        f.add_bytes("Cargo.toml", b"[package]\nname = \"\xff\"\n");
        f.targets_or_error();
    }
    {
        // kmutate on cli.lsrk: cli::render (op 19) on real answers. Clip
        // widths met exactly and with multibyte text, the `--json` command's
        // quoting, the status counts, the order of the Within section, the
        // row budget, and a path with a line break; then an unreadable llp/.
        let t54 = "T".repeat(54);
        let e54 = "\u{e9}".repeat(54);
        let mut f = Fixture::new(&[("src/a/b.rs", "LLP 1000 LLP 1001\n"), ("src/c.rs", "")]);
        let props = |n: &str, statuses: &[&str]| {
            let mut t = String::from("## Properties\n| Id | Statement | Check | Status |\n|---|---|---|---|\n");
            for (i, s) in statuses.iter().enumerate() {
                t += &format!("| `{n}/p{i}` | Statement {i} | `cargo test -p x t{i}` | {s} |\n");
            }
            t
        };
        let head = |n: &str, title: &str, governs: &str| {
            format!("# LLP {n}: {title}\n**Type:** RFC\n**Status:** Draft\n**Governs:** {governs}\n")
        };
        f.add("llp/1000-a.rfc.md", &(head("1000", &t54, "`src/a/b.rs`, `src/aaaaaaaaaaaaaaaaaaaaaaaaaa/`") + &props("1000", &["holds", "holds"])));
        f.add("llp/1001-a.rfc.md", &(head("1001", &e54, "`src/a/`") + &props("1001", &["fails"])));
        f.add("llp/1002-a.rfc.md", &(head("1002", "Within, all hold", "`src/a/b.rs`") + &props("1002", &["holds"])));
        f.add("llp/1003-a.rfc.md", &(head("1003", "Within, open", "`src/a/x/`") + &props("1003", &["unmeasured", "holds"])));
        for n in 1100..1112 {
            f.add(&format!("llp/{n}-a.rfc.md"), &(head(&n.to_string(), &format!("Doc {n}"), "`src/`") + &props(&n.to_string(), &["fails", "unmeasured"])));
        }
        let record = Record::read(&f.dir).unwrap();
        for (path, asked) in [
            ("src/a/b.rs", "src/a/b.rs"),
            ("src/a", "src/a"),
            ("src", "a-b_c.d/e:f=g@h%i+j,k"),
            ("src", "it's here"),
            ("src", "x\ny"),
            ("src", "a\\b\nc'd\re"),
            ("src", ""),
            ("src", "\u{e9}"),
        ] {
            let mut a = answer::answer(&f.dir, &record, path);
            if asked == "x\ny" {
                a.path = "x\ny".into();
            }
            let text = cli::render(&a, asked);
            println!("{}", json!(["trace", {"files": {}, "ops": [[19, [serde_json::to_value(&a).unwrap(), asked]]]}, text]));
        }
        drop(f);
        // Sections of every size around their share of the row budget.
        for k in 1..=14 {
            let mut f = Fixture::new(&[("src/x.rs", "")]);
            for i in 0..k {
                let n = 2000 + i;
                f.add(&format!("llp/{n}-a.rfc.md"), &(head(&n.to_string(), "W", &format!("`src/w{i}/`")) + &props(&n.to_string(), &["fails"])));
            }
            let record = Record::read(&f.dir).unwrap();
            let a = answer::answer(&f.dir, &record, "src");
            let text = cli::render(&a, "src");
            println!("{}", json!(["trace", {"files": {}, "ops": [[19, [serde_json::to_value(&a).unwrap(), "src"]]]}, text]));
        }
        let mut g = Fixture::new(&[("src/x.rs", "")]);
        g.add("llp", "not a directory");
        g.run("src");
    }
    {
        // kmutate on answer.lsrk: governing documents arriving out of order,
        // with equal keys (a stable sort), a citation after `_`, and a
        // malformed owners.toml and copy file in the findings.
        let doc = |n: &str, status: &str, governs: &str| {
            format!("# LLP {n}: D{n}\n**Type:** RFC\n**Status:** {status}\n**Governs:** {governs}\n")
        };
        let files = [
            ("llp/1000-a.rfc.md", doc("1000", "Draft", "`src/a/`")),
            ("llp/2000-a.rfc.md", doc("2000", "Draft", "`src/`")),
            ("llp/3000-a.rfc.md", doc("3000", "Draft", "`src/a/`")),
            ("llp/4000-a.rfc.md", doc("4000", "Draft", "`src/a/b.rs`")),
            ("llp/5000-a.rfc.md", doc("5000", "Stub", "`src/`")),
            ("llp/6000-a.rfc.md", doc("6000", "Stub", "`src/a/b.rs`")),
            ("llp/7000-a.rfc.md", doc("7000", "Draft", "`src/a/c/`")),
            ("llp/8000-a.rfc.md", doc("8000", "Draft", "`src/a/`")),
        ];
        let mut f = Fixture::new(&[(
            "src/a/b.rs",
            "_LLP 1000 xLLP 2000 9LLP 3000 LLP 4000 (LLP 5000) .LLP 6000\n",
        ), ("src/a/c/d.rs", "")]);
        for (name, text) in &files {
            f.add(name, text);
        }
        f.add("owners.toml", "[[owner]\npath = 'src/'\n");
        f.add("copied/a.toml", "[[copy]]\npath = 1\n");
        for path in ["src/a/b.rs", "src/a", "src"] {
            f.run(path);
        }
    }
    {
        // kmutate on tree.lsrk: the ignore lists (op 6), walking a path that
        // is a file or absent, ls-files names with spaces, and a root inside
        // a work tree below its top, ignored or not.
        for text in [
            Some("/\n*\n*/\nname/\n!x\n#c\na*b\na?b\na[b\nok\n*.tmp\n*a/b\n*a?\n*a[\n*!x\n*#y\n  spaced  \nx/y\n"),
            None,
        ] {
            let mut f = Fixture::new(&[]);
            if let Some(text) = text {
                f.add(".gitignore", text);
            }
            let (names, suffixes, _) = crate::stock_tree::oracle_ignore(&f.dir, "");
            f.emit(6, json!(null), json!({"names": names, "suffixes": suffixes}));
        }
        {
            let mut f = Fixture::new(&[]);
            f.add_bytes(".gitignore", b"\xff\nfoo\n");
            let (names, suffixes, _) = crate::stock_tree::oracle_ignore(&f.dir, "");
            f.emit(6, json!(null), json!({"names": names, "suffixes": suffixes}));
        }
        let mut f = Fixture::new(&[
            (".gitignore", "ign/\n"),
            ("a.rs", ""),
            (" lead.txt", ""),
            ("trail .txt", ""),
            ("sub/b.rs", ""),
            ("sub/ c .rs", ""),
            ("ign/d.rs", ""),
        ]);
        f.listing("a.rs");
        f.listing("missing");
        let git = |dir: &Path, args: &[&str]| Command::new("git").current_dir(dir).args(args).output().unwrap();
        assert!(git(&f.dir, &["init", "-q"]).status.success());
        let ls = |dir: &Path| {
            let out = git(dir, &["--literal-pathspecs", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", "."]);
            String::from_utf8(out.stdout).unwrap()
        };
        f.files[".git"] = json!(ls(&f.dir));
        f.listing("");
        for sub in ["sub", "ign"] {
            let dir = f.dir.join(sub);
            let prefix = git(&dir, &["rev-parse", "--show-prefix"]);
            let ignored = git(&dir, &["check-ignore", "-q", "."]);
            let files: serde_json::Map<String, Value> = f.files.as_object().unwrap().iter()
                .filter_map(|(k, v)| k.strip_prefix(&format!("{sub}/")).map(|k| (k.to_string(), v.clone())))
                .collect();
            let listing = tree::files(&dir, "");
            println!("{}", json!(["trace", {
                "files": files,
                "git": {
                    "prefix": [prefix.status.code().unwrap(), String::from_utf8(prefix.stdout).unwrap()],
                    "ignored": ignored.status.code().unwrap(),
                    "ls": ls(&dir),
                },
                "ops": [[5, ""]]}, {"files": listing.files, "source": listing.source}]));
        }
    }
    {
        // kmutate on checks.lsrk: target selection flags, a missing or
        // harness-less bin, manifests that do not parse, and the targets
        // cache, which keeps what it read when a file later changes.
        let mut f = Fixture::new(&[
            ("Cargo.toml", "[workspace]\nmembers=['p', 'q']\n"),
            ("p/Cargo.toml", "[package]\nname='p'\n[[bin]]\nname='nh'\npath='src/nh.rs'\nharness=false\n"),
            ("p/src/lib.rs", "#[test] fn in_lib() {}\n"),
            ("p/src/main.rs", "#[test] fn in_main() {}\n"),
            ("p/src/nh.rs", "fn main() {}\n"),
            ("p/tests/it.rs", "#[test] fn in_it() {}\n"),
            ("q/Cargo.toml", "[package]\nname='q'\n"),
            ("q/src/lib.rs", "#[test] fn q_test() {}\n"),
            ("bad/Cargo.toml", "[workspace\n"),
            ("big/Cargo.toml", "[workspace]\nmembers=['p']\nx=99999999999999999999\n"),
            ("huge/Cargo.toml", "[workspace]\nmembers=['p']\nx=1e400\n"),
        ]);
        let ws = Workspace::read(&f.dir).unwrap();
        let prefix = format!("{}/", f.dir.display());
        for cmd in [
            "cargo test -p p --bin p in_main",
            "cargo test -p p --bins in_main",
            "cargo test -p p --bin nope",
            "cargo test -p p --bin nh",
            "cargo test -p p --test it in_it",
            "cargo test -p p --lib in_lib",
            "cargo test -p p --no-run",
            "cargo test -p p --doc",
            "cargo test -p p --benches",
            "cargo test -p p --examples",
            "cargo test -p p --example x",
            "cargo test -p p --bench x",
            "cargo test --manifest-path bad/Cargo.toml -p p",
            "cargo test --manifest-path big/Cargo.toml -p p",
            "cargo test --manifest-path huge/Cargo.toml -p p",
            "cargo test --manifest-path q/Cargo.toml q_test",
        ] {
            let answer = ws.resolve_piece(cmd).err().map(|e| e.replace(&prefix, ""));
            ws_trace(&f.dir, &f.files, "", &[(105, json!(cmd), json!(answer))]);
        }
        let cmd = "cargo test -p q q_test";
        assert!(ws.resolve_piece(cmd).is_ok());
        let before = f.files.clone();
        f.add("q/src/lib.rs", "fn not_a_test() {}\n");
        let answer = ws.resolve_piece(cmd).err();
        let ws_answer = packages(&f.dir, "");
        println!("{}", json!(["trace",{"files":before,"ops":[[15,""],[105,cmd],[105,cmd,f.files]],"each":true},[ws_answer,null,answer]]));
        for root in ["big", "huge", "bad"] {
            assert!(Workspace::read(&f.dir.join(root)).is_err());
            println!("{}", json!(["trace",{"files":f.files,"ops":[[15,root]]},packages(&f.dir, root)]));
        }
    }
    {
        // kmutate on pool.lsrk: String::from_utf8_lossy on a record file
        // with invalid and truncated UTF-8, read through `cli::run`.
        let mut f = Fixture::new(&[("src/lib.rs", "")]);
        f.add_bytes(
            "llp/1000-x.rfc.md",
            b"# LLP 1000: T \xe0\x80 \xe0\xa0 \xe0\xa0x \xed\xa0 \xed\x9f \xf0\x80 \xf0\x90\x80 \xf0\x90\x80x \xf4\x90 \xf4\x8f\x80 \xe1\x80 \xf1 \xf1\x80\x80 \xc3 \xff z\n**Type:** RFC\n**Status:** Draft\n**Governs:** `src/`\n",
        );
        f.add_bytes("llp/2000-y.rfc.md", b"# LLP 2000: U \xf0\x90");
        f.run("src");
    }
    {
        // kmutate on pool.lsrk: a workspace member written with a final `/`.
        let f = Fixture::new(&[
            ("Cargo.toml", "[workspace]\nmembers=['p/']\n"),
            ("p/Cargo.toml", "[package]\nname='p'\n"),
            ("p/src/lib.rs", "#[test]\nfn acceptance() {}\n"),
        ]);
        let ws = Workspace::read(&f.dir).unwrap();
        // The path as Rust holds it; strip_prefix would drop the final `/`.
        let path = ws.package("p").map(|p| p.to_str().unwrap().replace(&format!("{}/", f.dir.display()), ""));
        ws_trace(&f.dir, &f.files, "", &[(106, json!("p"), json!(path))]);
        let cmd = "cargo test -p p acceptance";
        ws_trace(&f.dir, &f.files, "", &[(105, json!(cmd), json!(ws.resolve_piece(cmd).err()))]);
    }
    {
        // kmutate on discover.lsrk: the first `#[path]` of a module wins over
        // later attributes, and a `}` with no `{` leaves the depth at zero.
        let f = Fixture::new(&[
            ("Cargo.toml", "[package]\nname = \"p\"\n"),
            ("src/lib.rs", "}\n#[path = \"a.rs\"]\n#[allow(unused)]\nmod x;\n#[path = \"b.rs\"]\n#[path = \"c.rs\"]\nmod y;\n} }\n#[test] fn top() {}\n"),
            ("src/a.rs", "#[test] fn in_a() {}\n"),
            ("src/x.rs", "#[test] fn in_x() {}\n"),
            ("src/b.rs", "#[test] fn in_b() {}\n"),
            ("src/c.rs", "#[test] fn in_c() {}\n"),
        ]);
        f.targets();
    }
}

/// The panic message of one case, from a child process: the oracle aborts
/// on a panic, so each panicking case runs alone (`GV_ORACLE_CASE`).
fn panic_of(case: &str) -> String {
    let out = Command::new(std::env::current_exe().unwrap())
        .env("GV_ORACLE_CASE", case)
        .output()
        .unwrap();
    assert!(!out.status.success(), "case {case} did not panic");
    let err = String::from_utf8(out.stderr).unwrap();
    let body = err.split_once("panicked at ").unwrap().1.split_once(":\n").unwrap().1;
    body.split_once("\nnote:").map_or(body, |x| x.0).trim_end().to_string()
}

fn plan_record() -> Record {
    Record::parse(&[(
        "llp/1177-a-plan.rfc.md".into(),
        "# LLP 1177: A plan\n\n**Type:** RFC\n**Status:** Draft\n**Governs:** `x/`\n".into(),
    )])
}

/// Runs a case that panics in stock Rust; called by harvest's main.
pub fn panic_case(case: &str) {
    let mut record = plan_record();
    let f = Fixture::new(&[("x/a.rs", "LLP 1177\n")]);
    record.documents.clear();
    match case {
        "decisions" => {
            answer::decisions(&f.dir, &record, &["x/a.rs".to_string()]);
        }
        "answer" => {
            answer::answer(&f.dir, &record, "x");
        }
        _ => unreachable!(),
    }
}

fn answer_value(a: &answer::Answer) -> Value {
    let mut v = serde_json::to_value(a).unwrap();
    let unknown: Vec<_> = a.unknown.iter().map(|u| json!({"number":u.number,"sites":u.sites})).collect();
    let malformed: Vec<_> = a.malformed.iter().map(|m| json!({"file":m.file,"message":m.message})).collect();
    v["unknown"] = json!(unknown);
    v["malformed"] = json!(malformed);
    v
}

/// The inputs of the independent audit (AUDIT.md, findings 2 to 9), each
/// as the auditor gave it and as Rust answers it.
pub fn audit() {
    use exact_governs::answer::{Answer, Decision};
    use exact_governs::tree::Source;
    // Finding 2: a copy record written as a sequence (serde's derive takes
    // the fields in declaration order), and the datetime key a user writes
    // into the ownership map.
    for text in [
        "copy=[['p','f','o','c',true]]\n",
        "copy=[[]]\n",
        "copy=[['p']]\n",
        "copy=[['p','f','o','c']]\n",
        "copy=[['p','f','o','c','x']]\n",
        "copy=[[1,'f','o','c',true]]\n",
        "copy=[['p','f','o','c',true,99999999999999999999,{}]]\n",
        "copy=[['p','f','o','c',true],{path='q',from='f',oracle='o',check='c',gate=false}]\n",
        "copy=[['p','f',18446744073709551615,'c',true]]\n",
        "copy=[[1979-05-27,'f','o','c',true]]\n",
    ] {
        let f = Fixture::new(&[("copied/a.toml", text)]);
        f.copies();
    }
    for text in [
        "path='x'\nw={ '$__toml_private_datetime'='x' }\n",
        "path='x'\nw={ '$__toml_private_datetime'='1979-05-27T07:32:00.1200+05:45' }\n",
        "path='x'\nw={ '$__toml_private_datetime'='1979-05-27' }\n",
        "path='x'\nw={ '$__toml_private_datetime'='07:32' }\n",
        "path='x'\nw={ '$__toml_private_datetime'='1979-02-30' }\n",
        "path='x'\nw={ '$__toml_private_datetime'='1979-05-27 07:32:61' }\n",
        "path='x'\nw={ '$__toml_private_datetime'=1 }\n",
        "path='x'\nw={ '$__toml_private_datetime'=[] }\n",
        "path='x'\nw={ '$__toml_private_datetime'=99999999999999999999 }\n",
        "path='x'\nw={ '$__toml_private_datetime'='x', a=1 }\n",
        "path='x'\nw={ '!'=1, '$__toml_private_datetime'='x' }\n",
        "path='x'\nw={ '$__toml_private_datetime'='1979-05-27', n=99999999999999999999 }\n",
        "path='x'\nw=[{ '$__toml_private_datetime'='bad' }]\n",
        "'$__toml_private_datetime'='1979-05-27'\npath='x'\n",
        "[a]\n'$__toml_private_datetime'='1979-05-27'\npath='x'\n",
        "[a]\npath='x'\n[b]\npath='x/'\n'$__toml_private_datetime'='nope'\n",
        "path='x'\nw={ '$__toml_private_datetime'='x' }\nn=99999999999999999999\n",
        "path='x'\nn=99999999999999999999\nw={ '$__toml_private_datetime'='x' }\n",
        // toml_datetime's `FromStr` reads the string with its own lexer, so
        // text a TOML document never tokenizes this way is still its input.
        "path='x'\nw={ '$__toml_private_datetime'='19+7-05-27T07:32:00Z' }\n",
        "path='x'\nw={ '$__toml_private_datetime'='1979-05-27 junk' }\n",
        "path='x'\nw={ '$__toml_private_datetime'='1979-05-27T07:32:00Zjunk' }\n",
        "path='x'\nw={ '$__toml_private_datetime'='07:32:00Z' }\n",
        "path='x'\nw={ '$__toml_private_datetime'='1979-05-27t07:32z' }\n",
        "path='x'\nw={ '$__toml_private_datetime'='1979-05-27T07:32:00.000' }\n",
        "path='x'\nw={ '$__toml_private_datetime'='1979-05-27T07:32-00:00' }\n",
        "path='x'\nw={ '$__toml_private_datetime'='1979-05-27T07:32+05:45:00' }\n",
        "path='x'\nw={ '$__toml_private_datetime'='1979-05' }\n",
        "path='x'\nw={ '$__toml_private_datetime'='1979' }\n",
        "path='x'\nw={ '$__toml_private_datetime'='-1979-05-27' }\n",
        "path='x'\nw={ '$__toml_private_datetime'='1979-05-27T25:00' }\n",
        "path='x'\nw={ '$__toml_private_datetime'='07:60' }\n",
        "path='x'\nw={ '$__toml_private_datetime'='07:32:00.' }\n",
        "path='x'\nw={ '$__toml_private_datetime'='1979-05-27T07:32:00.1234567891Z' }\n",
        "path='x'\nw={ '$__toml_private_datetime'='1979-05-27_07:32' }\n",
        "path='x'\nw={ '$__toml_private_datetime'='2100-02-29' }\n",
        "path='x'\nw={ '$__toml_private_datetime'='2000-02-29' }\n",
        "path='x'\nw={ '$__toml_private_datetime'='1979-05-27 07' }\n",
        "path='x'\nw={ '$__toml_private_datetime'='1979-05-27T07:32+5:45' }\n",
        "path='x'\nw={ '$__toml_private_datetime'='1979-05-27T07:32+24:00' }\n",
        "path='x'\nw={ '$__toml_private_datetime'='1979-05-27T07:32:5' }\n",
        "path='x'\nw={ '$__toml_private_datetime'='7:32' }\n",
        "path='x'\nw={ '$__toml_private_datetime'='07:3' }\n",
        "path='x'\nw={ '$__toml_private_datetime'='1979-5-27' }\n",
    ] {
        let f = Fixture::new(&[("owners.toml", text)]);
        f.owner("x");
        f.owner("x/y");
    }
    // A Cargo.toml (read as a toml::Table) with the datetime key below its
    // root: Workspace::read, a member's name and discover::targets.
    for manifest in [
        "[workspace]\nmembers=['p']\nx={ '$__toml_private_datetime'='bad' }\n",
        "[workspace]\nmembers=['p']\nx={ '$__toml_private_datetime'='1979-05-27' }\n",
        "'$__toml_private_datetime'='bad'\n[workspace]\nmembers=['p']\n",
    ] {
        let f = Fixture::new(&[
            ("Cargo.toml", manifest),
            ("p/Cargo.toml", "[package]\nname='p'\n[package.metadata]\nwhen={ '$__toml_private_datetime'='bad' }\n"),
            ("p/src/lib.rs", "#[test] fn t() {}\n"),
        ]);
        ws_trace(&f.dir, &f.files, "", &[]);
        let err = discover::targets(&f.dir.join("p")).err().map(|e| e.replace(&format!("{}/", f.dir.display()), ""));
        println!("{}", json!(["trace", {"files": f.files, "ops": [[12, "p"]]}, err]));
    }

    // Finding 3: render with owner values the JSON reader must keep, counts
    // past u32, and decisions with equal sites in reverse number order.
    let blank = || Answer {
        path: "x".into(),
        kind: "file",
        files_read: 0,
        files_from: Source::Walk,
        documents: vec![],
        decisions: vec![],
        checks: vec![],
        owner: json!({"map": "absent"}),
        unknown: vec![],
        malformed: vec![],
    };
    let mut nested = json!(1);
    for _ in 0..124 {
        nested = json!([nested]);
    }
    let mut deeper = json!(1);
    for _ in 0..600 {
        deeper = json!([deeper]);
    }
    for entry in [
        json!({"path": "x", "w": -1}),
        json!({"path": "x", "w": 1.5}),
        json!({"path": "x", "w": -0.0}),
        json!({"path": "x", "w": 1e300}),
        json!({"path": "x", "w": 5e-324}),
        json!({"path": "x", "w": -9223372036854775808i64}),
        json!({"path": "x", "w": 18446744073709551615u64}),
        json!({"path": "x", "w": [1, -2.5, {"z": null, "a": "q\"\\\u{7f}\u{e9}"}]}),
        json!({"x": nested}),
        json!({"x": deeper}),
    ] {
        let mut a = blank();
        a.owner = json!({"map": "owners.toml", "entry": entry});
        println!("{}", json!(["trace", {"files": {}, "ops": [[19, [answer_value(&a), "x"]]]}, cli::render(&a, "x")]));
    }
    let decision = |number: &str, sites: usize| Decision {
        number: number.into(),
        title: "x".into(),
        status: "full",
        sites,
        sections: vec![],
    };
    for (files_read, decisions) in [
        (4294967296usize, vec![]),
        (18446744073709551615, vec![]),
        (0, vec![decision("0002", 4294967296), decision("0001", 4294967296)]),
        (0, vec![decision("0002", 1), decision("0001", 1)]),
        (0, vec![decision("0002", 1), decision("0001", 1), decision("0003", 2), decision("0001", 1)]),
        (0, vec![decision("0002", 9223372036854775807), decision("0001", 9223372036854775808)]),
    ] {
        let mut a = blank();
        a.files_read = files_read;
        a.decisions = decisions;
        println!("{}", json!(["trace", {"files": {}, "ops": [[19, [answer_value(&a), "x"]]]}, cli::render(&a, "x")]));
    }

    // Finding 4: queries read the caller's current documents. `index` is
    // `by_number` from when the record was parsed.
    {
        let f = Fixture::new(&[("x/a.rs", "LLP 1177 \u{a7}2\n")]);
        let fresh = plan_record();
        let index = crate::by_number(&fresh);
        let mut changed = plan_record();
        changed.documents[0].title = "changed".into();
        changed.documents[0].governs[0].text = "y/".into();
        let mut cleared = plan_record();
        cleared.documents.clear();
        let mut added = plan_record();
        let mut other = added.documents[0].clone();
        other.number = "2000".into();
        other.title = "other".into();
        added.documents.insert(0, other);
        for rec in [&fresh, &changed, &cleared, &added, &Record::default()] {
            let docs = crate::documents(&rec.documents);
            for path in ["x", "y", "x/a.rs"] {
                f.emit(101, json!([docs, path]), json!(answer::governing(rec, path)));
            }
        }
        // `get` looks the number up in `by_number` as it was parsed, then
        // indexes the current documents (for `cleared` that panics, in the
        // adapter as in stock, past K's answer).
        for (rec, by) in [(&fresh, &index), (&changed, &index), (&added, &index), (&Record::default(), &json!({}))] {
            let get = rec.get("1177").map(|d| rec.documents.iter().position(|x| std::ptr::eq(x, d)).unwrap());
            println!("{}", json!(["trace", {"files": {}, "ops": [[100, [by, "1177"]]]}, get]));
        }
        for rec in [&fresh, &changed, &added] {
            let docs = crate::documents(&rec.documents);
            let files = vec!["x/a.rs".to_string()];
            let (known, unknown) = answer::decisions(&f.dir, rec, &files);
            let sites: Vec<_> = unknown.iter().map(|u| json!({"number":u.number,"sites":u.sites})).collect();
            f.emit(102, json!([docs, index, files]), json!([known, sites]));
            f.emit(103, json!([docs, index, "x"]), answer_value(&answer::answer(&f.dir, rec, "x")));
        }
        for case in ["decisions", "answer"] {
            let arg = if case == "decisions" { json!([[], index, ["x/a.rs"]]) } else { json!([[], index, "x"]) };
            f.emit(if case == "decisions" { 102 } else { 103 }, arg, json!({"panic": panic_of(case)}));
        }
    }

    // Finding 5: --manifest-path read as a Path (components, its parent),
    // the targets cache keyed by an equal path, and the error's spelling.
    {
        let mut f = Fixture::new(&[
            ("Cargo.toml", "[workspace]\nmembers=['p']\n"),
            ("p/Cargo.toml", "[package]\nname='p'\n"),
            ("p/src/lib.rs", "#[test] fn check(){}\n"),
        ]);
        let ws = Workspace::read(&f.dir).unwrap();
        let first = "cargo test -p p";
        let before = f.files.clone();
        assert!(ws.resolve(first).is_ok());
        f.add("p/src/lib.rs", "");
        // K's root is `/repo`, which the runner serves from the fixture, so
        // a path that climbs above the root climbs out of it as in Rust.
        let dir = f.dir.display().to_string();
        let shown: Value = match packages(&f.dir, "") {
            Value::Object(m) => Value::Object(m.into_iter().map(|(k, v)| (k, json!(format!("/repo/{}", v.as_str().unwrap())))).collect()),
            v => v,
        };
        let mut ops = vec![json!([15, "/repo"]), json!([104, first])];
        let mut answers = vec![shown, json!(null)];
        for cmd in [
            "cargo test --manifest-path ./p/Cargo.toml",
            "cargo test --manifest-path p//Cargo.toml",
            "cargo test --manifest-path p/./Cargo.toml",
            "cargo test --manifest-path ./no/Cargo.toml",
            "cargo test --manifest-path ./no/./x/../Cargo.toml",
            "cargo test --manifest-path p/",
            "cargo test --manifest-path p",
            "cargo test --manifest-path .",
            "cargo test --manifest-path ./",
            "cargo test --manifest-path /",
            "cargo test --manifest-path p/Cargo.toml/.",
            "cargo test -p p",
        ] {
            ops.push(json!([105, cmd, f.files]));
            answers.push(json!(ws.resolve_piece(cmd).err().map(|e| e.replace(&dir, "/repo"))));
        }
        println!("{}", json!(["trace", {"files": before, "ops": ops, "each": true}, answers]));
    }
    // Finding 8: a long command; K's storage stays linear in its length.
    for n in [1usize, 128, 1024, 15000] {
        let f = Fixture::new(&[
            ("Cargo.toml", "[workspace]\nmembers=['p']\n"),
            ("p/Cargo.toml", "[package]\nname='p'\n"),
            ("p/src/lib.rs", ""),
        ]);
        let ws = Workspace::read(&f.dir).unwrap();
        let cmd = format!("cargo test -p p{}", " z".repeat(n));
        ws_trace(&f.dir, &f.files, "", &[(104, json!(cmd), json!(ws.resolve(&cmd).err()))]);
    }

    // Finding 6: targets compare roots as paths; `[bin.x]` is not an array;
    // automatic targets keep Rust's suffix test, sort by name after the
    // suffix is gone, and follow symlinks; `#[path]` needs `=` after `path`.
    let manifest = "[package]\nname='p'\n";
    let lib = "#[test] fn check(){}\n";
    for (extra, files) in [
        ("[[bin]]\nname='q'\npath='./src/lib.rs'\n", vec![]),
        ("[[bin]]\nname='q'\npath='src//lib.rs'\n", vec![]),
        ("[[bin]]\nname='q'\npath='src/./lib.rs'\n", vec![]),
        ("[bin.x]\nname='q'\n", vec![]),
        ("[[bin]]\nname='/abs/q'\n", vec![]),
        ("[[test]]\nname='t'\npath='src/lib.rs'\n", vec![]),
        ("bin=[1, 'q', {name=2}, {name='z'}]\n", vec![("src/bin/z.rs", "#[test] fn zz(){}\n")]),
        ("", vec![("tests/q.rs", ""), ("tests/q-extra.rs", ""), ("tests/a.b.rs", ""), ("tests/m/main.rs", "#[test] fn in_m(){}\n"), ("tests/m.rs", "#[test] fn in_m_rs(){}\n"), ("tests/n/x.rs", ""), ("tests/z.txt", "")]),
        ("", vec![("src/bin/q.rs", ""), ("src/bin/q-extra.rs", ""), ("src/bin/q/main.rs", "")]),
    ] {
        let mut f = Fixture::new(&[("Cargo.toml", &format!("{manifest}{extra}")), ("src/lib.rs", lib)]);
        for (name, text) in files {
            f.add(name, text);
        }
        f.targets();
    }
    {
        // T3, T4: an empty directory named `empty.rs`, files whose names
        // sort differently once `.rs` is gone, and a symlink to a file.
        let mut f = Fixture::new(&[("Cargo.toml", manifest), ("src/lib.rs", lib)]);
        fs::create_dir_all(f.dir.join("tests/empty.rs")).unwrap();
        f.files["tests/empty.rs"] = json!(null);
        f.targets();
        f.add("tests/q.rs", "");
        f.add("tests/q-extra.rs", "");
        std::os::unix::fs::symlink("../src/lib.rs", f.dir.join("tests/ref.rs")).unwrap();
        f.files["tests/ref.rs"] = json!(lib);
        f.files["@links"] = json!({"tests/ref.rs": "src/lib.rs"});
        f.targets();
    }
    for text in [
        "#[path(bad = \"y.rs\")] mod x;\n",
        "#[path = \"y.rs\"] mod x;\n",
        "#[path\u{2003}= \"y.rs\"] mod x;\n",
        "#[ path=\"y.rs\" ] mod x;\n",
        "#[path(x=  \"f27\"]\n#[path=\"y.rs\"] mod x;\n",
        "#[pathx = \"y.rs\"] mod x;\n",
        "#[path = y.rs] mod x;\n",
    ] {
        let f = Fixture::new(&[
            ("Cargo.toml", manifest),
            ("src/lib.rs", text),
            ("src/y.rs", "#[test] fn hit(){}\n"),
            ("src/x.rs", "#[test] fn plain(){}\n"),
            ("src/f27", "#[test] fn f27(){}\n"),
        ]);
        f.targets();
    }
    for attrs in [
        vec!["path(bad = \"y.rs\")"],
        vec!["path(x=  \"f27\"", "path=\"fallback\""],
        vec!["path\u{2003}=\u{3000}\"a\""],
        vec!["path =\"\""],
        vec!["  path  =  \"q\"  x"],
    ] {
        let attrs: Vec<String> = attrs.into_iter().map(String::from).collect();
        let answer = crate::stock_discover::oracle_path_attribute(&attrs);
        println!("{}", json!(["trace", {"files": {}, "ops": [[14, attrs]]}, answer]));
    }

    // Finding 7: a walk joins with `/` after a path ending in `/`; and a
    // path that is not UTF-8.
    {
        let f = Fixture::new(&[("p/tests/q.rs", ""), ("p/tests/q-extra.rs", ""), ("p/tests/sub/a.rs", "")]);
        for rel in ["p/tests/", "p/tests", "p//tests", "p/./tests/", "p/tests/sub/"] {
            f.listing(rel);
        }
    }
    {
        use std::os::unix::ffi::OsStrExt;
        for (root, cwd, arg) in [
            (&b"/r"[..], &b"/r/\xff"[..], "z"),
            (b"/r", b"/r/\xe2\x82", "z"),
            (b"/r\xff", b"/r\xff/a", "b"),
            (b"/r", b"/r/a\xffb/../c", "."),
            // kmutate on pool.lsrk: each maximal subpart of a bad sequence is
            // one U+FFFD in `to_string_lossy`, at every lead byte's bound.
            (b"/r", b"/r/\xe0\x80x\xe0\x9fx\xe0\xa0x\xe1\x80x\xed\x9fx\xed\xa0x\xee\x80", "z"),
            (b"/r", b"/r/\xf0\x80x\xf0\x8fx\xf0\x90x\xf0\x90\x80x\xf1\x80\x80x\xf3\xbf\xbfx\xf4\x8f\x80x\xf4\x90", "z"),
            (b"/r", b"/r/\xc3x\xffx\x80x\xdfx\xefx\xf5\x80\x80", "z"),
        ] {
            let bytes = |b: &[u8]| match std::str::from_utf8(b) {
                Ok(s) => json!(s),
                Err(_) => json!(b),
            };
            let answer = tree::relative(Path::new(std::ffi::OsStr::from_bytes(root)), Path::new(std::ffi::OsStr::from_bytes(cwd)), arg);
            println!("{}", json!([3, [bytes(root), bytes(cwd), arg], answer]));
        }
    }
}

/// Finding 11: the commands the stock suites resolve on the real tree.
/// pieces.rs resolves every `check` and `seeded` of a `[[piece]]` row
/// without an exception (`resolve_piece`); record.rs resolves the cargo and
/// bun strings it names, and the record's property checks (`resolve`).
/// These vectors are marked `disk`: the runner serves $RUST_TREE as `/repo`
/// rather than a file map, and every op's answer is Rust's on that tree.
pub fn real() {
    let root = PathBuf::from(std::env::var("RUST_TREE").expect("RUST_TREE names the pinned tree"));
    let dir = root.display().to_string();
    let ws = Workspace::read(&root).unwrap();
    let shown: Value = match packages(&root, "") {
        Value::Object(m) => Value::Object(m.into_iter().map(|(k, v)| (k, json!(format!("/repo/{}", v.as_str().unwrap())))).collect()),
        v => v,
    };
    let unique = |list: Vec<String>| -> Vec<String> {
        let mut seen = std::collections::BTreeSet::new();
        list.into_iter().filter(|c| seen.insert(c.clone())).collect()
    };
    let table: toml::Table = toml::from_str(&fs::read_to_string(root.join("pieces.toml")).unwrap()).unwrap();
    let mut pieces = Vec::new();
    for row in table["piece"].as_array().unwrap() {
        if row.get("exception").is_some() {
            continue;
        }
        for key in ["check", "seeded"] {
            if let Some(c) = row.get(key).and_then(|c| c.as_str()) {
                pieces.push(c.to_string());
            }
        }
    }
    let suite = fs::read_to_string(root.join("cli/governs/tests/record.rs")).unwrap();
    let named: Vec<String> = suite.split('"').filter(|s| s.starts_with("cargo ") || s.starts_with("bun ")).map(str::to_string).collect();
    let record = Record::read(&root).unwrap();
    let props: Vec<String> = record.documents.iter().flat_map(|d| d.properties.iter().filter_map(|p| p.check.clone())).collect();
    let groups: [(u32, Vec<String>); 4] = [(105, unique(pieces.clone())), (104, unique(pieces)), (104, unique(named)), (104, unique(props))];
    for (op, commands) in groups {
        let mut ops = vec![json!([15, "/repo"])];
        let mut answers = vec![shown.clone()];
        for c in commands {
            let got = if op == 105 { ws.resolve_piece(&c) } else { ws.resolve(&c) };
            ops.push(json!([op, c]));
            answers.push(json!(got.err().map(|e| e.replace(&dir, "/repo"))));
        }
        println!("{}", json!(["trace", {"disk": true, "each": true, "ops": ops}, answers]));
    }
}

/// kmutate on path.lsrk: `Path` semantics where only relative roots, roots
/// of several components, `.` and `..` inside them, or names like `a.` and
/// `.a` tell a fault apart.
pub fn paths() {
    let manifest = "[package]\nname='p'\n";
    let test = "#[test] fn t(){}\n";
    // Target roots compare as `PathBuf`s: `a.` and `.a` are names, not `..`,
    // and from a manifest in `""` the first component `a` is not `.`.
    for (dir, lib, bin) in [("/repo", "a.", "b."), ("/repo", ".a", ".b"), ("", "a", "b")] {
        let text = format!("{manifest}[lib]\npath='{lib}'\n[[bin]]\nname='q'\npath='{bin}'\n");
        let f = Fixture::new(&[("Cargo.toml", &text), (lib, test), (bin, "#[test] fn u(){}\n")]);
        if dir == "" {
            let data = inside(&f.dir, || target_data(&discover::targets(Path::new("")).unwrap()));
            f.emit(12, json!(""), data);
        } else {
            f.targets();
        }
    }
    // `--manifest-path` from relative roots: the error names the path
    // stripped of the root by components.
    {
        let ws = "[workspace]\nmembers=['p']\n";
        let mut files = vec![];
        for root in ["", "w/", "w/v/"] {
            files.push((format!("{root}Cargo.toml"), ws));
            files.push((format!("{root}p/Cargo.toml"), manifest));
            files.push((format!("{root}p/src/lib.rs"), test));
            files.push((format!("{root}bad/Cargo.toml"), "[workspace\n"));
        }
        let files: Vec<(&str, &str)> = files.iter().map(|(a, b)| (a.as_str(), *b)).collect();
        let f = Fixture::new(&files);
        for (root, cmd) in [
            ("", "cargo test --manifest-path ./bad/Cargo.toml/. -p p"),
            ("", "cargo test --manifest-path bad/./Cargo.toml -p p"),
            ("w/v", "cargo test --manifest-path bad/Cargo.toml -p p"),
            ("w/./v", "cargo test --manifest-path bad/Cargo.toml -p p"),
            ("w//v/", "cargo test --manifest-path bad/Cargo.toml -p p"),
            ("./w/v", "cargo test --manifest-path bad/Cargo.toml -p p"),
            ("w", "cargo test --manifest-path /w/bad/Cargo.toml -p p"),
            ("w", "cargo test --manifest-path ../w/bad/Cargo.toml -p p"),
        ] {
            let (map, answer) = inside(&f.dir, || {
                let map = match crate::stock_checks::oracle_packages(Path::new(root)) {
                    Ok(list) => Value::Object(list.into_iter().map(|(k, v)| (k, json!(v.to_str().unwrap()))).collect()),
                    Err(e) => json!(e),
                };
                (map, Workspace::read(Path::new(root)).unwrap().resolve_piece(cmd).err())
            });
            println!("{}", json!(["trace", {"files": f.files, "ops": [[15, root], [105, cmd]], "each": true}, [map, answer]]));
        }
    }
    // The same from an absolute root of three components (`/repo` is the
    // fixture): a manifest path equal to the root, one with `..` where the
    // root has a name, and one that differs in its last name.
    {
        let f = Fixture::new(&[("r/s/Cargo.toml", "[workspace]\nmembers=['p']\n"), ("r/s/p/Cargo.toml", manifest), ("r/s/p/src/lib.rs", test)]);
        let dir = f.dir.display().to_string();
        let ws = Workspace::read(&f.dir.join("r/s")).unwrap();
        let shown: Value = match packages(&f.dir, "r/s") {
            Value::Object(m) => Value::Object(m.into_iter().map(|(k, v)| (k, json!(format!("/repo/{}", v.as_str().unwrap())))).collect()),
            v => v,
        };
        for path in ["/repo/r/s", "/repo/r/../q/Cargo.toml", "/repo/r/q/Cargo.toml", "/repo/r/s/../s/bad"] {
            let cmd = format!("cargo test --manifest-path {path} -p p");
            let answer = ws.resolve_piece(&cmd.replace("/repo", &dir)).err().map(|e| e.replace(&dir, "/repo"));
            println!("{}", json!(["trace", {"files": f.files, "ops": [[15, "/repo/r/s"], [105, cmd]], "each": true}, [shown, answer]]));
        }
    }
    // `find_root` climbs `Path::parent` from relative and absolute starts.
    {
        let f = Fixture::new(&[("llp/x.md", ""), ("a/b/c/x", ""), ("a/b/llp/y.md", ""), ("d/e/x", "")]);
        for start in ["a/b/c", "a/./b//c/", "./a/b/c/..", "a/b/../b/c", "d/e", "d/./e/", "./d", "", ".", "d/e/..", "a/b/llp/..", "/repo/d/e", "/repo/./a/b/c/"] {
            let answer = if let Some(rest) = start.strip_prefix("/repo") {
                tree::find_root(Path::new(&format!("{dir}{rest}", dir = f.dir.display())))
                    .map(|p| p.to_str().unwrap().replace(&*f.dir.to_string_lossy(), "/repo"))
            } else {
                inside(&f.dir, || tree::find_root(Path::new(start))).map(|p| p.to_str().unwrap().to_string())
            };
            f.emit(4, json!(start), json!(answer));
        }
        // A start that is not UTF-8 travels as its bytes (kmutate on lib.lsrk).
        use std::os::unix::ffi::OsStrExt;
        for start in [&b"a/b/\xff"[..], b"a/b/c/\xfe/..", b"\xff"] {
            let answer = inside(&f.dir, || tree::find_root(Path::new(std::ffi::OsStr::from_bytes(start))));
            f.emit(4, json!(start), json!(answer.map(|p| p.to_str().unwrap().to_string())));
        }
    }
}

/// kmutate on copied.lsrk: empty documents, a map too big for the first
/// event loan, datetimes on day 01 and on 30 February of a leap year, and
/// copy fields holding numbers that do not convert.
pub fn copied_edges() {
    for text in ["", "# only a comment\n"] {
        let f = Fixture::new(&[("owners.toml", text), ("copied/a.toml", text)]);
        f.owner("x");
        f.copies();
    }
    {
        let mut text = String::from("path='x'\n");
        for i in 0..6000 {
            text.push_str(&format!("k{i}={i}\n"));
        }
        let f = Fixture::new(&[("owners.toml", &text)]);
        f.owner("x/y");
    }
    for value in ["1979-05-01", "2000-01-01T00:00:00Z", "2000-02-30", "2000-02-29T23:59:59.999999999-23:59"] {
        let f = Fixture::new(&[("owners.toml", &format!("path='x'\nw={{ '$__toml_private_datetime'='{value}' }}\n"))]);
        f.owner("x");
    }
    for fields in [
        "path=0xFFFF_FFFF_FFFF_FFFF\nfrom='f'\noracle='o'\ncheck='c'\ngate=true\n",
        "path='p'\nfrom=99999999999999999999\noracle='o'\ncheck='c'\ngate=true\n",
        "path='p'\nfrom='f'\noracle='o'\ncheck='c'\ngate=99999999999999999999\n",
        "path='p'\nfrom='f'\noracle='o'\ncheck=-9223372036854775809\ngate=true\n",
        "path='p'\nfrom='f'\noracle='o'\ncheck='c'\ngate=true\nextra=99999999999999999999\n",
    ] {
        let f = Fixture::new(&[("copied/a.toml", &format!("[[copy]]\n{fields}"))]);
        f.copies();
    }
}

/// kmutate on checks.lsrk: options that take a value on either side of
/// `--`, a member manifest too large for the first loans, and verbs other
/// than `test` through `resolve` and `resolve_piece`.
pub fn checks_edges() {
    let mut big = String::from("[package]\nname='q'\n[package.metadata]\n");
    for i in 0..6000 {
        big.push_str(&format!("k{i}={i}\n"));
    }
    let f = Fixture::new(&[
        ("Cargo.toml", "[workspace]\nmembers=['p']\n"),
        ("p/Cargo.toml", "[package]\nname='p'\n"),
        ("p/src/lib.rs", "#[test]\nfn always() {}\n#[test]\nfn t() {}\n"),
        ("p/src/main.rs", "fn main() {}\n"),
        ("q/Cargo.toml", &big),
        ("q/src/lib.rs", "#[test]\nfn q_test() {}\n"),
    ]);
    let ws = Workspace::read(&f.dir).unwrap();
    let prefix = format!("{}/", f.dir.display());
    for (piece, cmd) in [
        (false, "cargo test -p p --color always t"),
        (false, "cargo test -p p -Z nothing"),
        (false, "cargo test -p p --message-format nothing"),
        (false, "cargo test -p p --config nothing"),
        (false, "cargo test -p p --exclude nothing"),
        (false, "cargo test -p p --color nothing"),
        (false, "cargo test -p p -- --color always t"),
        (false, "cargo test -p p -- -Z nothing"),
        (false, "cargo test -p p -- --color nothing"),
        (false, "cargo test --manifest-path q/Cargo.toml q_test"),
        (false, "cargo test --manifest-path q/Cargo.toml nothing"),
        (false, "cargo run -p p"),
        (false, "cargo run -p nothing"),
        (true, "cargo build -p p"),
        (true, "cargo bench -p p"),
        (true, "cargo run -p p"),
    ] {
        let got = if piece { ws.resolve_piece(cmd) } else { ws.resolve(cmd) };
        let answer = got.err().map(|e| e.replace(&prefix, ""));
        ws_trace(&f.dir, &f.files, "", &[(if piece { 105 } else { 104 }, json!(cmd), json!(answer))]);
    }
}

/// kmutate on cli.lsrk: a superseded document, open properties whose ids
/// differ in width, and check commands that group or do not: a last word
/// that is not a test name, and one command of a group with another gate.
pub fn cli_edges() {
    use exact_governs::answer::{Answer, Check, Governing, PropertyAnswer, Scope};
    use exact_governs::tree::Source;
    let prop = |id: &str, status: &'static str| PropertyAnswer {
        id: id.into(),
        statement: format!("Statement of {id}"),
        check: None,
        status,
    };
    let doc = |number: &str, superseded_by: Vec<String>, properties: Vec<PropertyAnswer>| Governing {
        number: number.into(),
        title: format!("Doc {number}"),
        file: format!("llp/{number}-a.rfc.md"),
        status: "full",
        stated: "Draft".into(),
        scope: Scope::Path,
        patterns: vec!["x/".into()],
        supersedes: vec![],
        superseded_by,
        properties,
    };
    let check = |command: &str, gate: Option<bool>| Check {
        command: command.into(),
        gate,
        judges: vec![format!("1000/{}", command.len())],
    };
    let blank = || Answer {
        path: "x".into(),
        kind: "file",
        files_read: 0,
        files_from: Source::Walk,
        documents: vec![],
        decisions: vec![],
        checks: vec![],
        owner: json!({"map": "absent"}),
        unknown: vec![],
        malformed: vec![],
    };
    let mut answers = vec![];
    let mut a = blank();
    a.documents = vec![
        doc("1000", vec!["1001".into(), "1002".into()], vec![prop("1000/a", "fails"), prop("1000/much-longer-id", "unmeasured")]),
        doc("1001", vec![], vec![prop("1001/b", "holds"), prop("1001/mid-id", "fails")]),
    ];
    answers.push(a);
    for commands in [
        vec![("cargo test -p x T0", None), ("cargo test -p x T1", None), ("cargo test -p x T2", None)],
        vec![("cargo test -p x a-0", None), ("cargo test -p x a-1", None), ("cargo test -p x a-2", None)],
        vec![("cargo test -p x t0", None), ("cargo test -p x t1", None), ("cargo test -p x t2", None), ("cargo test -p x t3", Some(true))],
        vec![("cargo test -p x t0", Some(false)), ("cargo test -p x t1", None), ("cargo test -p x t2", Some(false)), ("cargo test -p x t3", Some(false))],
    ] {
        let mut a = blank();
        a.checks = commands.into_iter().map(|(c, g)| check(c, g)).collect();
        answers.push(a);
    }
    for a in answers {
        println!("{}", json!(["trace", {"files": {}, "ops": [[19, [answer_value(&a), "x"]]]}, cli::render(&a, "x")]));
    }
}

/// kmutate on tree.lsrk: a tracked file deleted from the work tree (git
/// lists it, `is_file` drops it), a `.gitignore` that is not UTF-8 (read as
/// empty), and the ignore test itself (op 7), which had no vector.
pub fn tree_edges() {
    {
        let mut f = Fixture::new(&[("a.rs", ""), ("gone.rs", ""), ("sub/b.rs", "")]);
        let git = |args: &[&str]| Command::new("git").current_dir(&f.dir).args(args).output().unwrap();
        assert!(git(&["init", "-q"]).status.success());
        assert!(git(&["add", "gone.rs", "sub/b.rs"]).status.success());
        fs::remove_file(f.dir.join("gone.rs")).unwrap();
        fs::remove_file(f.dir.join("sub/b.rs")).unwrap();
        fs::remove_dir(f.dir.join("sub")).unwrap();
        let out = git(&["--literal-pathspecs", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", "."]);
        let ls = String::from_utf8(out.stdout).unwrap();
        assert!(ls.contains("gone.rs"));
        f.files.as_object_mut().unwrap().remove("gone.rs");
        f.files.as_object_mut().unwrap().remove("sub/b.rs");
        f.files[".git"] = json!(ls);
        f.listing("");
    }
    {
        let mut f = Fixture::new(&[("a.rs", ""), ("skipme/x.rs", ""), ("y.tmp", "")]);
        f.add_bytes(".gitignore", b"skipme\n*.tmp\n\xff\n");
        f.listing("");
    }
    {
        let f = Fixture::new(&[(".gitignore", "build/\n*.tmp\nskipme\n/rooted\n")]);
        for name in ["build", "x.tmp", "skipme", "keep", "target", ".git", ".hidden", "a.rs", "rooted", "tmp", ""] {
            let (names, suffixes, skip) = crate::stock_tree::oracle_ignore(&f.dir, name);
            f.emit(7, json!([{"names": names, "suffixes": suffixes}, name]), json!(skip));
        }
    }
}

/// kmutate on answer.lsrk: words that begin with `L` but are not `LLP `,
/// and citations joined by ` or `, ` and ` and `, `.
pub fn answer_edges() {
    let f = Fixture::new(&[
        ("src/lib.rs", "// LLX 0042 LQP 0043 L 0044 LL 0049\n// LLP 0045 or 0046 and 0047, 0048 or x\n"),
        ("src/b.rs", "LLP 0050 or LLP 0051 §2 or 0052\n"),
    ]);
    let files = vec!["src/lib.rs".to_string(), "src/b.rs".to_string()];
    let (known, unknown) = answer::decisions(&f.dir, &Record::default(), &files);
    let sites: Vec<_> = unknown.iter().map(|u| json!({"number":u.number,"sites":u.sites})).collect();
    f.emit(102, json!([[], {}, files]), json!([known, sites]));
}
