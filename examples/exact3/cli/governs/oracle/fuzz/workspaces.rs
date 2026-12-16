// Workspaces: `Workspace::resolve` and `resolve_piece` on generated commands,
// and `Workspace::read`'s package map, with the host's requests served from disk.
use super::*;

pub(crate) fn make_fuzz_workspace(dir: &Path) {
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir.join("alpha/src/bin")).unwrap();
    std::fs::create_dir_all(dir.join("alpha/tests")).unwrap();
    std::fs::create_dir_all(dir.join("beta/src")).unwrap();
    std::fs::write(
        dir.join("Cargo.toml"),
        "[workspace]\nmembers = [\"alpha\", \"beta\"]\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("alpha/Cargo.toml"),
        "[package]\nname = \"alpha-pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("alpha/src/lib.rs"),
        "#[cfg(test)]\nmod tests {\n    #[test]\n    fn alpha_one() {}\n    #[test]\n    #[ignore]\n    fn alpha_slow() {}\n}\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("alpha/src/bin/tool.rs"),
        "#[test]\nfn bin_check() {}\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("alpha/tests/integ.rs"),
        "#[test]\nfn integ_pass() {}\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("beta/Cargo.toml"),
        "[package]\nname = \"beta-pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("beta/src/lib.rs"),
        "#[test]\nfn beta_only() {}\n",
    )
    .unwrap();
}

pub(crate) fn gen_cargo_piece(rng: &mut Rng) -> String {
    let heads = [
        "cargo test",
        "cargo test -p alpha-pkg",
        "cargo test --package alpha-pkg",
        "cargo test --package=alpha-pkg",
        "cargo test -p beta-pkg",
        "cargo test -p missing-pkg",
        "cargo test --workspace",
        "cargo nextest run -p alpha-pkg",
        "cargo check -p alpha-pkg",
        "bun test",
        "npm test",
        "",
        "   ",
        "cargo",
        "cargo test -p",
    ];
    let flags = [
        "",
        " --lib",
        " --bin tool",
        " --bin=tool",
        " --bin nope",
        " --bin",
        " --bins",
        " --test integ",
        " --test=integ",
        " --test nope",
        " --test",
        " --tests",
        " --all-targets",
        " --doc",
        " --ignored",
        " --include-ignored",
        " --exact",
        " --nocapture",
        " --quiet",
        " -q",
        " --release",
        " --offline",
        " --locked",
        " --features foo",
        " --features=foo",
        " --no-default-features",
        " --all-features",
        " --target x86_64",
        " --manifest-path Cargo.toml",
        " --color always",
        " --unknown-flag",
        " --skip alpha_one",
        " --skip=alpha_one",
        " --skip",
    ];
    let filters = [
        "",
        " alpha_one",
        " alpha_slow",
        " alpha_on",
        " tests::alpha_one",
        " bin_check",
        " integ_pass",
        " beta_only",
        " missing_test",
        " 'alpha_one'",
        " \"alpha_one\"",
        " --",
        " -- --exact",
        " -- --ignored",
        " -- --include-ignored",
        " -- --skip alpha_one",
        " -- --nocapture",
        " -- alpha_one",
        " -- --test-threads=1",
        " -- --test-threads 1",
    ];
    let mut s = (*rng.pick(&heads)).to_string();
    let nf = rng.usize(4);
    for _ in 0..nf {
        s.push_str(rng.pick(&flags));
    }
    let nk = rng.usize(3);
    for _ in 0..nk {
        s.push_str(rng.pick(&filters));
    }
    if rng.bool(1, 12) {
        s.push_str(rng.pick(&["\t", "\u{00a0}", " 'unclosed", " \"unclosed", " \\", "\n"]));
    }
    s
}

pub(crate) fn gen_cargo_cmd(rng: &mut Rng) -> String {
    let pieces = 1 + rng.usize(3);
    let mut s = gen_cargo_piece(rng);
    for _ in 1..pieces {
        s.push_str(rng.pick(&[" && ", " ; ", " | ", " || ", " & ", ";", "&&"]));
        s.push_str(&gen_cargo_piece(rng));
    }
    s
}

/// A file name as K reads it: a string, or its bytes when not UTF-8.
pub(crate) fn os_value(name: &std::ffi::OsStr) -> Value {
    use std::os::unix::ffi::OsStrExt;
    match name.to_str() {
        Some(s) => json!(s),
        None => json!(name.as_bytes()),
    }
}

pub(crate) fn io_real(root: &Path, op: u32, name: &str) -> (u32, Vec<u8>) {
    let path = root.join(name);
    let resp: std::io::Result<Vec<u8>> = match op {
        1 => std::fs::read(path),
        2 => std::fs::read_dir(path).map(|d| {
            let entries: Vec<_> = d
                .map(|e| match e {
                    Ok(e) => {
                        let kind = match e.file_type() {
                            Ok(t) if t.is_file() => 1,
                            Ok(t) if t.is_dir() => 2,
                            _ => 3,
                        };
                        json!([kind, os_value(&e.file_name())])
                    }
                    Err(e) => json!([4, e.to_string()]),
                })
                .collect();
            serde_json::to_vec(&entries).unwrap()
        }),
        3 => {
            return (
                match path.metadata() {
                    Ok(m) if m.is_dir() => 2,
                    Ok(m) if m.is_file() => 1,
                    Ok(_) => 3,
                    Err(_) => 0,
                },
                vec![],
            )
        }
        4..=6 => {
            let mut git = std::process::Command::new("git");
            git.arg("-C").arg(root);
            match op {
                4 => git.args(["rev-parse", "--show-prefix"]),
                5 => git.args(["check-ignore", "-q", "."]),
                _ => git
                    .args(["--literal-pathspecs", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--"])
                    .arg(name),
            };
            return match git.output() {
                Ok(o) => (o.status.code().unwrap_or(-1) as u32, o.stdout),
                Err(_) => (255, vec![]),
            };
        }
        _ => panic!("unexpected io op {op}"),
    };
    match resp {
        Ok(v) => (0, v),
        Err(e) => (
            if e.kind() == std::io::ErrorKind::NotFound { 1 } else { 2 },
            e.to_string().into_bytes(),
        ),
    }
}

pub(crate) fn fuzz_checks(total: usize, threads: usize, work_dir: &Path) -> usize {
    let ws_dir = work_dir.join("fuzz-ws");
    make_fuzz_workspace(&ws_dir);
    let ws_dir_arc = Arc::new(ws_dir);

    run_parallel("checks::Workspace::resolve+resolve_piece", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0x6666_0000_0000_0006u64 ^ (tid as u64).wrapping_mul(0x9e37));
        let ws = Workspace::read(&ws_dir_arc).unwrap();
        let mut kbuf = KBuf::new(1 << 18, 1 << 21, 1 << 16);
        let mut base = PathBuf::new();
        let init = kbuf.call_io(15, &json!(ws_dir_arc.as_path()), |req, name| {
            if req == 7 {
                base = PathBuf::from(name);
                (0, vec![])
            } else {
                io_real(&base, req, name)
            }
        });
        assert!(init.is_object(), "workspace init failed: {init}");

        for idx in start..end {
            let use_piece = (idx & 1) == 0;
            let cmd = if use_piece {
                gen_cargo_piece(&mut rng)
            } else {
                gen_cargo_cmd(&mut rng)
            };
            let rust = if use_piece {
                ws.resolve_piece(&cmd)
            } else {
                ws.resolve(&cmd)
            };
            let op = if use_piece { 105 } else { 104 };
            let mut base2 = ws_dir_arc.as_path().to_owned();
            let kv = kbuf.call_io(op, &json!(cmd), |req, name| {
                if req == 7 {
                    base2 = PathBuf::from(name);
                    (0, vec![])
                } else {
                    io_real(&base2, req, name)
                }
            });
            let k = match kv.as_str() {
                Some(e) => Err(e.to_string()),
                None => {
                    if !kv.is_null() {
                        return Err(format!("idx={idx} non-null non-str K result: {kv}"));
                    }
                    Ok(())
                }
            };
            if rust != k {
                return Err(format!(
                    "idx={idx} op={op} cmd={cmd:?}\n  rust={rust:?}\n  k   ={k:?}"
                ));
            }
        }
        Ok(())
    })
}

/// `checks::Workspace::read` (its private package map) against K op 15, on
/// a generated root manifest and members written to disk.
pub(crate) fn fuzz_workspace(total: usize, threads: usize, work_dir: &Path) -> usize {
    run_parallel("checks::Workspace::read", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0x5151_0000_0000_0015u64 ^ (tid as u64).wrapping_mul(0x9e37));
        let mut kbuf = KBuf::new(65536, 262144, 65536);
        let root = thread_root(work_dir, "workspace", tid);
        for d in ["p", "q", "r/s"] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        for idx in start..end {
            let members: Vec<String> = (0..rng.usize(4))
                .map(|_| rng.pick(&["'p'", "'./p'", "'p/'", "'p//'", "'q'", "'r/s'", "'r/./s'", "'missing'", "1", "true", "{a=1}", "''", "'.'"]).to_string())
                .collect();
            let mut text = match rng.usize(8) {
                0 => String::new(),
                1 => "[workspace]\n".to_string(),
                2 => "[workspace]\nmembers = 'p'\n".to_string(),
                _ => format!("[workspace]\nmembers = [{}]\n", members.join(", ")),
            };
            if rng.bool(1, 4) {
                text.push_str(&format!("x = {}\n", gen_toml_val(&mut rng, 1)));
            }
            let mut raw = text.into_bytes();
            if rng.bool(1, 4) {
                mutate_bytes(&mut rng, &mut raw);
            }
            std::fs::write(root.join("Cargo.toml"), &raw).unwrap();
            if idx % 8 == start % 8 || rng.bool(1, 4) {
                for d in ["p", "q", "r/s"] {
                    let mut m = gen_manifest(&mut rng);
                    if rng.bool(1, 3) {
                        m = format!("[package]\nname = {}\n", rng.pick(&["'p'", "'q'", "'s'", "'p'", "5", "''"])).into_bytes();
                    }
                    std::fs::write(root.join(d).join("Cargo.toml"), m).unwrap();
                }
            }
            let rust = match stock_checks::oracle_packages(&root) {
                Ok(list) => Value::Object(list.into_iter().map(|(k, v)| (k, json!(v.to_string_lossy()))).collect()),
                Err(e) => json!(e),
            };
            let mut base = PathBuf::new();
            let k = kbuf.call_io(15, &json!(root), |req, name| {
                if req == 7 {
                    base = PathBuf::from(name);
                    (0, vec![])
                } else {
                    io_real(&base, req, name)
                }
            });
            if rust != k {
                return Err(format!("idx={idx} root={:?}\n  rust={rust}\n  k   ={k}", String::from_utf8_lossy(&raw)));
            }
        }
        Ok(())
    })
}
