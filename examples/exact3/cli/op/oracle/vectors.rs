use exact_diag::{Applicability, Class, Diagnostic, Severity};
use exact_op::*;
use serde_json::{json, to_string as json_text, Value};
fn bytes(s: &str) -> String {
    format!(
        "b\"{}\"",
        s.bytes().map(|b| format!("\\x{b:02x}")).collect::<String>()
    )
}
fn emit(mode: u32, strict: bool, input: String, key: &str, expected: String) {
    println!("\tif not op_vector(mode: {mode}, strict: {strict}, s: {}, key: {}, expected: {}): return false",bytes(&input),bytes(key),bytes(&expected));
}
fn record_verdict(ds: &[Diagnostic], strict: bool) -> Verdict {
    let v = Verdict::of(ds, strict);
    emit(
        8,
        strict,
        json_text(ds).unwrap(),
        "",
        json_text(&(v.word(), v.exit_code())).unwrap(),
    );
    v
}
fn record_envelope(verb: Option<&str>, out: Outcome, receipt: Receipt, strict: bool) -> Envelope {
    let input = json_text(&(
        verb,
        &out.result,
        &out.text,
        &out.findings,
        &out.next,
        &out.artifacts,
        &receipt,
    ))
    .unwrap();
    let e = Envelope::new(verb, out, receipt, strict);
    emit(0, strict, input.clone(), "", json_text(&e).unwrap());
    emit(7, strict, input, "", json_text(&e.text).unwrap());
    e
}
fn request(n: i64) -> Request {
    Request {
        verb: "go",
        host: Some("web"),
        target: None,
        flags: [("strict", true), ("help", false)].into(),
        args: [
            ("x", Some(Arg::Integer(n))),
            ("f", Some(Arg::Path("foo/a".into()))),
            ("a", Some(Arg::String("é".into()))),
            ("empty", None),
        ]
        .into(),
        cwd: "/tmp".into(),
        argv: vec!["exact".into(), "go".into()],
    }
}
fn pack(r: &Request) -> String {
    let args = r
        .args
        .iter()
        .map(|(k, v)| {
            (
                (*k).to_string(),
                match v {
                    None => Value::Null,
                    Some(Arg::String(x)) => json!([1, x]),
                    Some(Arg::Path(p)) => json!([2, p]),
                    Some(Arg::Integer(n)) => json!([3, n]),
                },
            )
        })
        .collect::<serde_json::Map<_, _>>();
    json_text(&(r.verb, r.host, &r.target, &r.flags, args, &r.argv, &r.cwd)).unwrap()
}
fn sample(seed: u64) -> (Outcome, Receipt) {
    let r = request(seed as i64);
    let mut out = Outcome::new(json!({"n":seed,"ok":true}), "done\n");
    out.next.push(Next {
        argv: vec!["keep".into()],
        why: "first".into(),
        applicability: Applicability::None,
    });
    out.artifacts.push(Artifact {
        path: "é".into(),
        bytes: seed,
        revision: "r".into(),
    });
    let mut child = finding(Severity::Warning)
        .fix(Fix::command("old", Applicability::None, ["keep"]))
        .fix(Fix::command(
            "maybe",
            Applicability::PossiblyWrong,
            ["do", "it"],
        ))
        .fix(Fix::command("step", Applicability::None, ["do it"]));
    child.class = [
        Class::Usage,
        Class::Finding,
        Class::Environment,
        Class::Internal,
    ][seed as usize % 4];
    out.findings.push(
        finding(Severity::Warning)
            .consequence(finding(Severity::Warning).consequence(child))
            .fix(Fix::edit("skip", Applicability::MachineApplicable, vec![]))
            .fix(Fix::command(
                "yes",
                Applicability::MachineApplicable,
                ["do", "it"],
            )),
    );
    (
        out,
        Receipt {
            tool: "exact".into(),
            version: "1".into(),
            argv: r.argv.clone(),
            input: r.input(),
            elapsed_ms: seed,
        },
    )
}
fn main() {
    harvest();
    println!("pub fn test_op_seed() -> bool:");
    let mut seed = 171u64;
    for i in 0..6 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let (o, r) = sample(seed);
        record_envelope(Some("go"), o, r, i % 2 == 0);
    }
    for n in [i64::MIN, 0, i64::MAX] {
        let r = request(n);
        let s = pack(&r);
        emit(1, false, s.clone(), "", json_text(&r.input()).unwrap());
        emit(
            2,
            false,
            s.clone(),
            "strict",
            json_text(&r.flag("strict")).unwrap(),
        );
        emit(
            3,
            false,
            s.clone(),
            "empty",
            json_text(&r.string("empty")).unwrap(),
        );
        emit(4, false, s.clone(), "a", json_text(&r.string("a")).unwrap());
        emit(5, false, s.clone(), "f", json_text(&r.path("f")).unwrap());
        emit(6, false, s, "x", json_text(&r.integer("x")).unwrap());
    }
    println!("\treturn true");
}
