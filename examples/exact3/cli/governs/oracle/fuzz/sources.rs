// Rust sources and manifests: the lexer, `discover::targets` and `#[path]`.
use super::*;

pub(crate) fn gen_rust_src(rng: &mut Rng) -> String {
    let frags = [
        " ", "\t", "\n", "\r\n", "\u{00a0}", "\u{2003}",
        "fn", "mod", "pub", "async", "unsafe", "test_1", "_foo", "αβ", "café", "r#fn",
        "{", "}", ";", "(", ")", "::", "=>",
        "#[test]", "#[ignore]", "#[path = \"a.rs\"]", "#[cfg(test)]", "#[a[b]]", "#[a = \"x\\\"y]\"]",
        "#![allow(unused)]", "#![a[b]]", "#[unclosed", "#![unclosed", "#", "#!",
        "// line comment\n", "// eof comment", "/* block */", "/* nested /* inner */ outer */", "/* unclosed", "/*",
        "\"str\"", "\"esc\\\"quote\"", "\"unclosed\\", "\"unclosed",
        "b\"bytes\"", "c\"cstr\"", "r\"raw\"", "r#\"raw \" #\"#", "br##\"x\"##", "cr\"y\"", "r#\"unclosed",
        "r#ident", "b'a'", "'a'", "'\\''", "'\\n'", "'\\u{1f600}'", "'static", "'a", "'",
        "\"\\é\"", "'\\é'", "'\\", "#[é", "#[a = \"\\é\"]",
        "0", "42", "@", "$",
    ];
    let n = 1 + rng.usize(10);
    let mut s = String::with_capacity(128);
    for _ in 0..n {
        s.push_str(rng.pick(&frags));
    }
    s
}

pub(crate) fn fuzz_discover_lex(total: usize, threads: usize) -> usize {
    run_parallel("discover::lex", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0x8888_0000_0000_0008u64 ^ (tid as u64).wrapping_mul(0x9e37));
        let mut kbuf = KBuf::new(65536, 262144, 65536);
        for idx in start..end {
            let src = gen_rust_src(&mut rng);
            let r: Vec<(u32, String)> = stock_discover::oracle_lex(&src);
            let kv = kbuf.call(13, &json!(src));
            let k: Vec<(u32, String)> = serde_json::from_value(kv).unwrap();
            if r != k {
                return Err(format!("idx={idx} src={src:?}\n  rust={r:?}\n  k   ={k:?}"));
            }
        }
        Ok(())
    })
}

pub(crate) fn gen_manifest(rng: &mut Rng) -> Vec<u8> {
    let mut s = String::new();
    if rng.bool(9, 10) {
        s.push_str("[package]\n");
        if rng.bool(9, 10) {
            s.push_str(rng.pick(&["name = \"fpkg\"\n", "name = \"f-pkg\"\n", "name = 'lit'\n", "name = 5\n", "name = \"\"\n"]));
        }
        s.push_str(rng.pick(&["", "version = \"0.1.0\"\n", "edition.workspace = true\n", "autotests = false\n", "autobins = false\n", "autotests = \"no\"\n"]));
    }
    for _ in 0..rng.usize(3) {
        match rng.usize(5) {
            0 => s.push_str(rng.pick(&["[lib]\n", "[lib]\ntest = false\n", "[lib]\nharness = false\n", "[lib]\npath = \"src/other.rs\"\n", "lib = 3\n"])),
            1 => s.push_str(rng.pick(&["[[test]]\nname = \"it\"\n", "[[test]]\nname = \"it\"\nharness = false\n", "[[test]]\nname = \"it\"\ntest = false\n", "[[test]]\npath = \"tests/it.rs\"\n", "[[test]]\nname = \"it\"\npath = \"tests/it.rs\"\n"])),
            2 => s.push_str(rng.pick(&[
                "[[bin]]\nname = \"fpkg\"\n", "[[bin]]\nname = \"tool\"\npath = \"src/lib.rs\"\n", "[[bin]]\nname = \"b\"\n",
                // AUDIT.md finding 6: equal paths spelled differently, and
                // `bin` or `test` that is not an array of tables.
                "[[bin]]\nname = \"q\"\npath = \"./src/lib.rs\"\n", "[[bin]]\nname = \"q\"\npath = \"src//lib.rs\"\n",
                "[[bin]]\nname = \"q\"\npath = \"src/./lib.rs\"\n", "[[test]]\nname = \"q\"\npath = \"tests/./it.rs\"\n",
                "[bin.x]\nname = \"q\"\n", "bin = 3\n", "bin = [1, 'x']\n", "[test.y]\nname = \"it\"\n", "test = [[]]\n",
            ])),
            3 => s.push_str(rng.pick(&["[dependencies]\nserde = \"1\"\n", "[workspace]\n", "# comment\n", "\n", "[features]\ndefault = []\n"])),
            _ => {
                s.push_str("x = ");
                s.push_str(&gen_toml_val(rng, 1));
                s.push('\n');
            }
        }
    }
    let mut raw = s.into_bytes();
    if rng.bool(1, 2) {
        mutate_bytes(rng, &mut raw);
    }
    raw
}

pub(crate) fn gen_lib(rng: &mut Rng) -> String {
    let mut src = String::new();
    let n = 1 + rng.usize(4);
    for i in 0..n {
        if rng.bool(1, 2) {
            src.push_str(rng.pick(&["#[test]\n", "#[tokio::test]\n", "#[test]\n#[ignore]\n", "#[ignore = \"why\"]\n#[test]\n"]));
        }
        if rng.bool(1, 3) {
            src.push_str(rng.pick(&["pub ", "async ", "unsafe ", "pub async "]));
        }
        src.push_str(&format!("fn t_{i}() {{ {} }}\n", gen_rust_src(rng)));
        if rng.bool(1, 4) {
            src.push_str(&format!("mod m_{i} {{ #[test] fn inner_{i}() {{}} }}\n"));
        }
        if rng.bool(1, 6) {
            src.push_str(&format!("{}mod it;\n", gen_attr(rng)));
        }
    }
    src
}

/// An attribute body around `path`: the forms Rust's `path_attribute`
/// accepts and the near misses it refuses (AUDIT.md finding 6, T5).
pub(crate) fn gen_attr(rng: &mut Rng) -> String {
    let frags = [
        " ", "\t", "\u{a0}", "\u{2003}", "\n", "path", "path", "paths", "pat", "(", ")", "=", "==", "\"", "\"it.rs\"",
        "\"tests/it.rs\"", "\"../src/lib.rs\"", "'", "x", "bad", ",", "]", "[", "\\", "\"\"", "é", "test", "#",
    ];
    let mut a = String::new();
    for _ in 0..1 + rng.usize(7) {
        a.push_str(rng.pick(&frags));
    }
    format!("#[{a}]\n")
}

pub(crate) fn targets_json(rust: &Result<Vec<discover::Target>, String>) -> Value {
    match rust {
        Ok(ts) => json!(ts
            .iter()
            .map(|t| json!({
                "kind": match t.kind {
                    discover::Kind::Lib => "lib",
                    discover::Kind::Bin => "bin",
                    discover::Kind::Test => "test",
                },
                "name": t.name,
                "harness": t.harness,
                "tests": t.tests.iter().map(|x| json!({"name": x.name, "ignored": x.ignored})).collect::<Vec<_>>(),
            }))
            .collect::<Vec<_>>()),
        Err(e) => json!(e),
    }
}

/// `discover::targets` on a package written to disk: a generated (and half
/// the time byte-edited) manifest over a generated library and test file.
/// Rust reads the files itself; K reads them through the host shim.
pub(crate) fn fuzz_targets(total: usize, threads: usize, work_dir: &Path) -> usize {
    run_parallel("discover::targets", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0xAAAA_0000_0000_000Au64 ^ (tid as u64).wrapping_mul(0x9e37));
        let mut kbuf = KBuf::new(65536, 262144, 65536);
        let dir = thread_root(work_dir, "targets", tid);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::create_dir_all(dir.join("tests")).unwrap();
        for idx in start..end {
            let manifest = gen_manifest(&mut rng);
            std::fs::write(dir.join("Cargo.toml"), &manifest).unwrap();
            if rng.bool(1, 8) {
                // Automatic targets: a directory with or without `main.rs`, a
                // directory named `*.rs`, a link, names that sort with a suffix.
                for sub in ["src/bin", "tests"] {
                    let _ = std::fs::remove_dir_all(dir.join(sub));
                    std::fs::create_dir_all(dir.join(sub)).unwrap();
                    for _ in 0..rng.usize(5) {
                        let name = *rng.pick(&["a.rs", "a-b.rs", "a.b.rs", "m.rs", "q.rs", "q-x.rs", "z.txt", ".rs", "é.rs"]);
                        match rng.usize(5) {
                            0 => { let _ = std::fs::create_dir_all(dir.join(sub).join(name.trim_end_matches(".rs")).join("x")); }
                            1 => { let d = dir.join(sub).join(name.trim_end_matches(".rs")); let _ = std::fs::create_dir_all(&d); let _ = std::fs::write(d.join("main.rs"), gen_lib(&mut rng)); }
                            2 => { let _ = std::fs::create_dir_all(dir.join(sub).join(name)); }
                            3 => { let _ = std::os::unix::fs::symlink("../src/lib.rs", dir.join(sub).join(name)); }
                            _ => { let _ = std::fs::write(dir.join(sub).join(name), gen_lib(&mut rng)); }
                        }
                    }
                }
                std::fs::write(dir.join("tests/it.rs"), gen_lib(&mut rng)).unwrap();
            }
            if idx % 16 == start % 16 || rng.bool(1, 8) {
                std::fs::write(dir.join("src/lib.rs"), gen_lib(&mut rng)).unwrap();
                std::fs::write(dir.join("tests/it.rs"), gen_lib(&mut rng)).unwrap();
            }
            let rust = targets_json(&discover::targets(&dir));
            let mut base = PathBuf::new();
            let kv = kbuf.call_io(12, &json!(dir), |req, name| {
                if req == 7 {
                    base = PathBuf::from(name);
                    (0, vec![])
                } else {
                    io_real(&base, req, name)
                }
            });
            if rust != kv {
                return Err(format!(
                    "idx={idx} manifest={:?}\n  rust={rust}\n  k   ={kv}",
                    String::from_utf8_lossy(&manifest)
                ));
            }
        }
        Ok(())
    })
}

/// `discover::path_attribute` (private) against K op 14.
pub(crate) fn fuzz_path_attribute(total: usize, threads: usize) -> usize {
    run_parallel("discover::path_attribute", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0x5151_0000_0000_0014u64 ^ (tid as u64).wrapping_mul(0x9e37));
        let mut kbuf = KBuf::new(4096, 16384, 4096);
        for idx in start..end {
            let attrs: Vec<String> = (0..1 + rng.usize(3))
                .map(|_| {
                    let a = gen_attr(&mut rng);
                    a[2..a.len() - 2].to_string()
                })
                .collect();
            let rust = json!(stock_discover::oracle_path_attribute(&attrs));
            let k = kbuf.call(14, &json!(attrs));
            if rust != k {
                return Err(format!("idx={idx} attrs={attrs:?}\n  rust={rust}\n  k   ={k}"));
            }
        }
        Ok(())
    })
}
