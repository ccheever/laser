#![allow(dead_code)]
mod k {
    include!("abi/manual.rs");
}
include!("loan.rs");
include!("publish.rs");

fn extra(e: &Envelope) -> Vec<u8> {
    let mut row = Loan(vec![]);
    row.word(e.envelope);
    row.opt(&e.verb, |w, s| w.string(s));
    row.value(&e.result);
    row.0
}
fn main() {
    let mut capture = Loan(vec![]);
    for i in 0..48 {
        let mut e = exact_cli::run(
            &[["version", "bad", "help"][i % 3].into()],
            std::path::Path::new("."),
        );
        e.receipt.elapsed_ms = i as u64;
        e.receipt.argv = vec![
            "build".into(),
            "🦀".into(),
            "--out".into(),
            "directory".into(),
        ];
        e.text = ["body", "line\n", "", "🔎: ok"][i % 4].into();
        e.result = serde_json::json!({"ok":true,"nested":[0,1,i,1.5], "empty":null});
        if i % 4 == 2 {
            e.findings.push(exact_cli::internal("panic", None));
            e.findings
                .push(exact_cli::output_failed("stdout", "disk full"));
        }
        let mut terminal = format!("{}: {}", e.verdict.word(), e.text);
        for d in &e.findings {
            terminal.push_str(&format!("\n{}", exact_diag::render(d)));
        }
        terminal.push('\n');
        let json = serde_json::to_string(&e).unwrap() + "\n";
        assert_eq!(web_output(&e, false), terminal.as_bytes());
        assert_eq!(web_output(&e, true), json.as_bytes());
        if i < 4 {
            for field in [
                Loan::envelope(&e).0,
                extra(&e),
                terminal.into_bytes(),
                json.into_bytes(),
            ] {
                capture.len(field.len());
                capture.0.extend(field);
            }
        }
    }
    std::fs::write("web-output.bin", capture.0).unwrap();
    println!("96");
}
