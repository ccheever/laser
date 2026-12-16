#![allow(dead_code)]
mod bridge {
    pub mod library {
        include!(env!("XCLI_BINDINGS"));
    }
}
mod render;
include!("loan.rs");
use exact_diag::Applicability;
use exact_op::{Artifact, Next, Outcome, Receipt, Verdict};
use serde_json::json;
fn case(i: usize) -> Envelope {
    let mut out = Outcome::new(
        json!(0),
        ["", "🎲\r\n", "two\nlines", "\u{0}", "abc\n\n"][i % 5],
    );
    if i & 1 != 0 {
        out.next.push(Next {
            argv: vec!["exact".to_string(), "x y".to_string(), "😸é".to_string()],
            why: "extra".into(),
            applicability: Applicability::MachineApplicable,
        });
        out.next.push(Next {
            argv: vec!["x'y".to_string(), "".into()],
            why: "'''".into(),
            applicability: Applicability::PossiblyWrong,
        });
    }
    if i & 2 != 0 {
        out.artifacts.push(Artifact {
            path: "🌎".into(),
            bytes: u64::MAX,
            revision: "abc".into(),
        });
        out.artifacts.push(Artifact {
            path: "root".into(),
            bytes: 0,
            revision: "".into(),
        });
    }
    if i & 4 != 0 {
        let mut d = exact_cli::internal("panic 🎲", Some("path:1:2"));
        d.consequences
            .push(exact_cli::output_failed("stdout", "error"));
        out.findings.push(d);
    }
    if i & 8 != 0 {
        let d:Diagnostic=serde_json::from_value(json!({"id":"custom","class":"finding","severity":"error","message":"m","doc":"d",
            "range":{"file":"p","start":0,"end":1,"line":1,"column":2},"related":[],"consequences":[],
            "fixes":[{"title":"f","applicability":"none","action":{"kind":"edit","files":[{"file":"f","revision":"r","replacements":[{"start":1,"end":2,"text":"t"}]}]}}]})).unwrap();
        out.findings.push(d);
    }
    let mut e = Envelope::new(
        Some("fix"),
        out,
        Receipt {
            tool: "exact".into(),
            version: "1.0".into(),
            argv: vec!["exact".into(), "".into(), "a'ß 🎲".into()],
            elapsed_ms: u64::MAX,
            input: if i & 16 == 0 {
                json!(null)
            } else {
                json!({"q":[false,true,1.5,-0.0,1e-19,"\t\n🚀",{"a":"b","c":[]},u64::MAX,i64::MIN]})
            },
        },
        false,
    );
    if i & 32 != 0 {
        e.verdict = Verdict::Usage;
        e.exit_code = -5;
    }
    e
}

fn main() {
    if let Some(task) = std::env::args().nth(1) {
        let start = if task.ends_with("-diagnostics") { 7 } else { 1 };
        let rows: Vec<_> = (0..24).map(|i| case(start + 16 * (i % 4))).collect();
        let now = std::time::Instant::now();
        for e in &rows {
            let text = if task.starts_with("rust") {
                exact_cli::render::envelope(e)
            } else {
                render::envelope(e)
            };
            std::hint::black_box(text);
        }
        println!("{} {}", now.elapsed().as_nanos(), rows.len());
        return;
    }
    let mut raw = Loan(vec![]);
    for i in 0..100 {
        let e = case(i);
        let answer = exact_cli::render::envelope(&e);
        assert_eq!(render::envelope(&e), answer, "row {i}");
        if [0, 1, 2, 3, 4, 8, 15, 16, 19, 31, 32, 63].contains(&i) {
            let g = Loan::envelope(&e).0;
            raw.len(g.len());
            raw.0.extend(g);
            raw.string(&answer);
        }
    }
    std::fs::write("render.bin", raw.0).unwrap();
    println!("100");
}
