#![allow(dead_code, unused_imports)]
mod check;
mod check_admit;
#[cfg(typed)]
mod bridge {
    pub mod library {
        include!(env!("XCLI_BINDINGS"));
    }
}
#[cfg(typed)]
mod parse;
use contract::{CheckDiagnostic, CheckReport, CompileError, DiagnosticFix};
use contract_syntax::Span;
use contract_types::HoleInfo;
use exact_diag::{ids, Diagnostic, Range};
use exact_op::{Outcome, Request};
use serde_json::{json, Value};
use std::{fs, path::Path};

fn request(host: Option<&'static str>) -> Request {
    Request {
        verb: "check",
        host,
        target: Some("a\"b.contract".into()),
        argv: vec!["exact".into(), "check".into()],
        flags: Default::default(),
        args: Default::default(),
        cwd: "editor".into(),
    }
}

fn diagnostic(id: &str, bits: u32, span: Span) -> CheckDiagnostic {
    let error = CompileError {
        pass: if bits & 1 == 0 { "check" } else { "warning" },
        id: id.into(),
        message: "Bad α\nvalue?".into(),
        span,
        file: if bits & 16 != 0 {
            Some(Path::new("editor/lib.contract").into())
        } else {
            None
        },
        related: Box::new([]),
    };
    let hole = (bits & 2 != 0).then(|| HoleInfo {
        context: "view".into(),
        expected: if bits & 4 != 0 {
            String::new()
        } else {
            "string".into()
        },
        in_scope: vec![("title".into(), "string".into())],
        candidates: vec!["title".into(), "二".into()],
    });
    let mut fixes = vec![];
    if bits & 8 != 0 {
        for applicability in [
            contract::FixApplicability::MachineApplicable,
            contract::FixApplicability::PossiblyWrong,
            contract::FixApplicability::None,
        ] {
            fixes.push(DiagnosticFix {
                title: "Repair".into(),
                applicability,
                files: vec![contract::FileReplacement {
                    file: "editor/src.contract".into(),
                    revision: "sha256:abc".into(),
                    replacements: vec![],
                }],
            });
        }
    }
    CheckDiagnostic { error, hole, fixes }
}

fn outcome(o: Outcome) -> Value {
    json!([o.result, o.text, o.findings, o.next, o.artifacts])
}
fn report(ok: bool, diagnostics: Vec<CheckDiagnostic>, src: Option<&str>) -> CheckReport {
    let file = "editor/a\"b.contract".to_string();
    let mut files = std::collections::BTreeMap::new();
    if let Some(s) = src {
        files.insert(file.clone(), s.into());
        files.insert("editor/lib.contract".into(), s.into());
    }
    CheckReport {
        file,
        ok,
        diagnostics,
        files,
    }
}
fn main() {
    let ids = [
        "lower-termination-bound",
        "lower-control-unnamed",
        "analyze-read-after-assign",
        "lower-control-image-unnamed",
        "lower-press-not-control",
        "type-hole",
        "custom\né",
        "",
    ];
    let spans = [
        (1, 1, 1),
        (1, 3, 5),
        (1, 4, 2),
        (2, 1, u32::MAX),
        (3, 0, 2),
        (0, 1, 2),
        (9, 1, 2),
        (2, 0, 1),
    ];
    let req = request(None);
    #[cfg(typed)]
    if std::env::args().nth(1).as_deref() == Some("generated") {
        compare_generated(&ids);
        return;
    }
    if let Some(task) = std::env::args().nth(1) {
        let mut time = std::time::Duration::ZERO;
        let batch = if task == "many" { 64 } else { 1 };
        for _ in 0..128 {
            let rows = (0..batch)
                .map(|i| diagnostic(ids[i % 8], i as u32 % 32, Span::at(1, 2, 4, 0)))
                .collect();
            let report = report(false, rows, Some("aαβ\n🚀\n"));
            let start = std::time::Instant::now();
            let result = std::hint::black_box(check::projection(&req, report, vec![]));
            time += start.elapsed();
            assert_eq!(result.findings.len(), batch);
        }
        println!("{} 128", time.as_nanos());
        return;
    }
    for (j, id) in ids.into_iter().enumerate() {
        for bits in 0..32 {
            let (a, b, c) = spans[(j + bits as usize) % spans.len()];
            let src = match (bits as usize / 3 + j) % 5 {
                0 => None,
                1 => Some(""),
                _ => Some("aαβ\n🚀\n"),
            };
            let item = diagnostic(id, bits, Span::at(a, b, c, 0));
            let hole = item.hole.as_ref().map(contract::edits::hole_info_json);
            let input = json!([
                id,
                item.error.message,
                src,
                hole,
                [a, b, c, bits & 1, src.is_some() as u32, (bits >> 3) & 1],
                if bits & 16 != 0 {
                    "lib.contract"
                } else {
                    "a\"b.contract"
                }
            ]);
            let got = check::projection(&req, report(bits & 1 != 0, vec![item], src), vec![]);
            println!("{}", json!(["issue", input, outcome(got)]));
        }
    }
    for host in [
        None,
        Some("web"),
        Some("ios"),
        Some("macos"),
        Some("android"),
        Some("preview"),
        Some(""),
        Some("other"),
    ] {
        let req = request(host);
        for kind in 0..10 {
            let mut target = vec![];
            let mut items = vec![];
            if kind >= 2 {
                let mut d = Diagnostic::new(
                    if kind % 2 == 0 {
                        ids::CHECK_FINDING
                    } else {
                        ids::CHECK_WARNING
                    },
                    "target issue\nβ",
                );
                if kind >= 4 {
                    d = d.range(Range {
                        file: if kind >= 6 {
                            "exact:origin"
                        } else {
                            "other.contract"
                        }
                        .into(),
                        start: 3,
                        end: 7,
                        line: 27,
                        column: 2,
                    });
                }
                target.push(d);
            }
            if kind >= 8 {
                items.push(diagnostic("type-hole", 2, Span::at(2, 1, 3, 0)));
                items.push(diagnostic("custom", 3, Span::at(1, 2, 5, 0)));
            }
            let got = check::projection(
                &req,
                report(kind != 1 && kind < 8, items, Some("aαβ\n🚀\n")),
                target,
            );
            println!("{}", json!(["final", [host, kind], outcome(got)]));
        }
    }
}

// Resolve all typed completions before entering either projection.
#[cfg(typed)]
fn compare_generated(ids: &[&str]) {
    let mut seed = 0x9a730eed6037u64;
    let mut next = || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 32) as u32
    };
    let mut counts = [0; 6];
    for i in 0..1000000 {
        let n = next();
        let host = [
            None,
            Some(""),
            Some("web"),
            Some("ios"),
            Some("android"),
            Some("preview"),
            Some("macos"),
            Some("other"),
        ][n as usize % 8];
        let mut req = request(host);
        req.target = Some(format!("test/{i} {} \t\\Ω\"\0.contract", next()));
        let bits = next() % 32;
        let mut rows = Vec::new();
        let mut targets = Vec::new();
        if n & 8 != 0 {
            let line = next() % 5;
            let col = next() % 7;
            let end = if n & 2048 == 0 { next() % 10 } else { next() };
            let key = ids[next() as usize % ids.len()];
            let mut d = diagnostic(key, bits, Span::at(line, col, end, 0));
            d.error.message = format!("{} 中文\n\t{i}", next());
            rows.push(d);
        }
        if n & 16 != 0 {
            let id = if n & 32 != 0 {
                ids::CHECK_WARNING
            } else {
                ids::CHECK_FINDING
            };
            let mut d = Diagnostic::new(id, format!("target {i}"));
            if n & 64 != 0 {
                d = d.range(Range {
                    file: if n & 128 == 0 { "file" } else { "exact:source" }.into(),
                    line: next() as usize,
                    column: 4,
                    start: 2,
                    end: 4,
                })
            }
            targets.push(d);
        }
        let ok = rows.is_empty() || bits & 1 != 0;
        let features = [
            !rows.is_empty(),
            !rows.is_empty() && bits & 2 != 0,
            !rows.is_empty() && bits & 8 != 0,
            !targets.is_empty(),
            !targets.is_empty() && targets[0].range.is_some(),
            rows.is_empty() && targets.is_empty(),
        ];
        for (c, t) in counts.iter_mut().zip(features) {
            *c += t as usize
        }
        let src = if n & 256 != 0 {
            Some("aαβ\n🚀\n")
        } else {
            None
        };
        let report = report(ok, rows, src);
        let rust = check::original_projection(&req, report.clone(), targets.clone());
        let k = check::projection(&req, report, targets);
        assert_eq!(rust.text, k.text, "case {i}");
        assert_eq!(rust.result, k.result, "case {i}");
        assert_eq!(
            serde_json::to_vec(&rust.findings).unwrap(),
            serde_json::to_vec(&k.findings).unwrap(),
            "case {i}"
        );
    }
    println!("{}", json!({"cases":1000000,"features":counts}));
}
