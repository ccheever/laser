// Reuse the field projection, then let Rust's original Serialize impls
// decide byte order, escaping and enum spelling independently of K.
#![allow(unused_imports, dead_code)]
use exact_op::Artifact;
use serde_json::json;
include!("loan_fields.in");
fn main() {
    let doc: Value = serde_json::from_str(include_str!("diagnostic_valid.json")).unwrap();
    let mut f: Diagnostic = serde_json::from_value(doc["findings"][0].clone()).unwrap();
    let a = Artifact {
        path: "out".into(),
        revision: "rev".into(),
        bytes: u64::MAX,
    };
    let n = Next {
        argv: vec!["fix".into(), "a\n🍏".into()],
        why: "try".into(),
        applicability: Applicability::PossiblyWrong,
    };
    for class in [
        Class::Finding,
        Class::Usage,
        Class::Environment,
        Class::Internal,
    ] {
        f.class = class;
        let mut w = Loan::default();
        w.row(6, 3);
        w.finding(&f);
        w.artifact(&a);
        w.next(&n);
        let expected = serde_json::to_string(&(&f, &a, &n)).unwrap();
        println!(
            "{}",
            json!([String::from_utf8(w.text).unwrap(), w.rows, expected])
        );
    }
}
