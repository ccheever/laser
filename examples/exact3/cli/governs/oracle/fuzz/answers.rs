// Answers: `cli::render` on generated values and `cli::run` on generated trees.
use super::*;

pub(crate) fn gen_text(rng: &mut Rng) -> String {
    let mut s = String::new();
    for _ in 0..rng.usize(4) {
        s.push_str(rng.pick(&["x", "src/lib.rs", "LLP 1000", " ", "\n", "\r", "`", "é", "\u{2028}", "a b", "\"", "\\", "-", "#", "0001", "·"]));
    }
    s
}

pub(crate) fn gen_json_value(rng: &mut Rng, depth: usize) -> Value {
    match rng.usize(if depth > 3 { 6 } else { 8 }) {
        0 => json!(null),
        1 => json!(rng.bool(1, 2)),
        2 => json!(*rng.pick(&[0i64, -1, 1, 42, i64::MIN, i64::MAX])),
        3 => json!(*rng.pick(&[u64::MAX, 4294967296u64, 9223372036854775808u64])),
        4 => json!(*rng.pick(&[1.5f64, -0.0, 1e300, 5e-324, -2.5, 0.1, 1e21, 1e-7])),
        5 => json!(gen_text(rng)),
        6 => Value::Array((0..rng.usize(3)).map(|_| gen_json_value(rng, depth + 1)).collect()),
        _ => Value::Object((0..rng.usize(3)).map(|_| (gen_text(rng), gen_json_value(rng, depth + 1))).collect()),
    }
}

pub(crate) fn answer_value(a: &exact_governs::answer::Answer) -> Value {
    let mut v = serde_json::to_value(a).unwrap();
    let unknown: Vec<_> = a.unknown.iter().map(|u| json!({"number": u.number, "sites": u.sites})).collect();
    let malformed: Vec<_> = a.malformed.iter().map(|m| json!({"file": m.file, "message": m.message})).collect();
    v["unknown"] = json!(unknown);
    v["malformed"] = json!(malformed);
    v
}

/// `cli::render` against K op 19 on generated answers: owner entries of any
/// JSON, counts past u32, decisions with equal sites (AUDIT.md finding 3).
pub(crate) fn fuzz_render(total: usize, threads: usize) -> usize {
    use exact_governs::answer::{Answer, Check, Decision, Governing, PropertyAnswer, Scope, Unknown};
    run_parallel("cli::render", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0x5151_0000_0000_0019u64 ^ (tid as u64).wrapping_mul(0x9e37));
        let mut kbuf = KBuf::new(65536, 262144, 65536);
        let words: [&'static str; 8] = ["full", "stub", "file", "absent", "directory", "holds", "fails", "unmeasured"];
        let count = |rng: &mut Rng| -> usize {
            *rng.pick(&[0usize, 1, 2, 3, 7, 4294967295, 4294967296, usize::MAX, 9223372036854775808])
        };
        for idx in start..end {
            let numbers = ["0001", "0002", "1000", "0010", "9999"];
            let a = Answer {
                path: gen_text(&mut rng),
                kind: *rng.pick(&["file", "directory", "absent"]),
                files_read: count(&mut rng),
                files_from: if rng.bool(1, 2) { tree::Source::Git } else { tree::Source::Walk },
                documents: (0..rng.usize(3))
                    .map(|_| Governing {
                        number: rng.pick(&numbers).to_string(),
                        title: gen_text(&mut rng),
                        file: gen_text(&mut rng),
                        status: *rng.pick(&words),
                        stated: gen_text(&mut rng),
                        scope: if rng.bool(1, 2) { Scope::Path } else { Scope::Within },
                        patterns: (0..rng.usize(3)).map(|_| gen_text(&mut rng)).collect(),
                        supersedes: (0..rng.usize(2)).map(|_| rng.pick(&numbers).to_string()).collect(),
                        superseded_by: (0..rng.usize(2)).map(|_| rng.pick(&numbers).to_string()).collect(),
                        properties: (0..rng.usize(3))
                            .map(|_| PropertyAnswer {
                                id: gen_text(&mut rng),
                                statement: gen_text(&mut rng),
                                check: if rng.bool(1, 2) { Some(gen_text(&mut rng)) } else { None },
                                status: *rng.pick(&words[5..]),
                            })
                            .collect(),
                    })
                    .collect(),
                decisions: (0..rng.usize(5))
                    .map(|_| Decision {
                        number: rng.pick(&numbers).to_string(),
                        title: gen_text(&mut rng),
                        status: *rng.pick(&words),
                        sites: count(&mut rng),
                        sections: (0..rng.usize(3)).map(|_| gen_text(&mut rng)).collect(),
                    })
                    .collect(),
                checks: (0..rng.usize(3))
                    .map(|_| Check {
                        command: gen_text(&mut rng),
                        gate: *rng.pick(&[None, Some(true), Some(false)]),
                        judges: (0..rng.usize(3)).map(|_| gen_text(&mut rng)).collect(),
                    })
                    .collect(),
                owner: match rng.usize(4) {
                    0 => json!({"map": "absent"}),
                    1 => json!({"map": "owners.toml", "entry": null}),
                    2 => json!({"map": "malformed", "error": {"file": "owners.toml", "message": gen_text(&mut rng)}}),
                    _ => json!({"map": "owners.toml", "entry": gen_json_value(&mut rng, 0)}),
                },
                unknown: (0..rng.usize(3))
                    .map(|_| Unknown {
                        number: rng.pick(&numbers).to_string(),
                        sites: (0..1 + rng.usize(2))
                            .map(|_| exact_diag::Range { file: gen_text(&mut rng), start: count(&mut rng) % 1000, end: count(&mut rng) % 1000, line: 1 + rng.usize(9), column: 1 + rng.usize(9) })
                            .collect(),
                    })
                    .collect(),
                malformed: (0..rng.usize(2))
                    .map(|_| exact_governs::copied::Malformed { file: gen_text(&mut rng), message: gen_text(&mut rng) })
                    .collect(),
            };
            let asked = gen_text(&mut rng);
            let rust = json!(exact_governs::cli::render(&a, &asked));
            let k = kbuf.call(19, &json!([answer_value(&a), asked]));
            if rust != k {
                return Err(format!("idx={idx} answer={}\n  rust={rust}\n  k   ={k}", answer_value(&a)));
            }
        }
        Ok(())
    })
}

/// `cli::run` (the `exact governs` handler) against K op 20 on a generated
/// tree on disk: a record, sources, an ownership map and a copy record, asked
/// from rotating directories about rotating targets. Result, text and
/// findings are compared.
pub(crate) fn fuzz_run(total: usize, threads: usize, work_dir: &Path) -> usize {
    run_parallel("cli::run", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0x5151_0000_0000_0020u64 ^ (tid as u64).wrapping_mul(0x9e37));
        let mut kbuf = KBuf::new(65536, 262144, 65536);
        let root = thread_root(work_dir, "run", tid);
        for d in ["llp", "src/a", "copied", "empty"] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        std::fs::write(root.join("src/a/b.rs"), "// LLP 1000\n").unwrap();
        for idx in start..end {
            if idx % 32 == start % 32 || rng.bool(1, 8) {
                for i in 0..3 {
                    let (name, text) = gen_md_doc(&mut rng);
                    let _ = name;
                    std::fs::write(root.join(format!("llp/100{i}-d.rfc.md")), text).unwrap();
                }
                let mut lib = gen_cite_input(&mut rng, idx).into_bytes();
                if rng.bool(1, 16) {
                    lib.push(0xff);
                }
                std::fs::write(root.join("src/lib.rs"), lib).unwrap();
                let mut owners = gen_owners_toml(&mut rng);
                if rng.bool(1, 4) {
                    mutate_bytes(&mut rng, &mut owners);
                }
                std::fs::write(root.join("owners.toml"), owners).unwrap();
                std::fs::write(root.join("copied/a.toml"), gen_copied_toml(&mut rng)).unwrap();
            }
            let cwd = root.join(rng.pick(&["", "src", "src/a", "llp", "missing", "empty"]));
            let target = rng.pick(&[None, Some("."), Some("src"), Some("src/"), Some("src/lib.rs"), Some("src/a/b.rs"), Some("../x"), Some("llp"), Some("missing"), Some("a b"), Some("é"), Some("src//a/./b.rs"), Some("")]).map(str::to_string);
            let request = exact_op::Request {
                verb: "governs",
                host: None,
                target: target.clone(),
                flags: Default::default(),
                args: Default::default(),
                argv: vec![],
                cwd: cwd.clone(),
            };
            let out = exact_governs::cli::run(&request);
            let rust = json!({"result": out.result, "text": out.text, "findings": serde_json::to_value(&out.findings).unwrap()});
            let mut base = PathBuf::new();
            let mut k = kbuf.call_io(20, &json!([cwd, target]), |req, name| {
                if req == 7 {
                    base = PathBuf::from(name);
                    (0, vec![])
                } else {
                    io_real(&base, req, name)
                }
            });
            let k = json!({"result": k["result"].take(), "text": k["text"].take(), "findings": k["findings"].take()});
            if rust != k {
                return Err(format!("idx={idx} cwd={cwd:?} target={target:?}\n  rust={rust}\n  k   ={k}"));
            }
        }
        Ok(())
    })
}
