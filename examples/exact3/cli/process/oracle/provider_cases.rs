// Generate constructor events independently from the stock Request and Envelope.
fn events(out: &mut Loan, v: &Value) {
    match v {
        Value::Object(map) => {
            out.word(3);
            for (k, v) in map {
                out.word(5);
                out.string(k);
                events(out, v)
            }
            out.word(4)
        }
        Value::String(s) => {
            out.word(6);
            out.string(s)
        }
        Value::Null => out.word(7),
        Value::Bool(true) => out.word(8),
        Value::Bool(false) => out.word(12),
        Value::Number(n) => {
            if let Some(u) = n.as_u64() {
                out.word(9);
                out.wide(u)
            } else {
                out.word(10);
                out.wide(n.as_i64().unwrap() as u64)
            }
        }
        Value::Array(_) => unreachable!(),
    }
}
fn project(rows: &mut Loan, kind: u32, input: Vec<u8>, expected: Loan) {
    rows.word(kind);
    rows.len(input.len());
    rows.0.extend(input);
    rows.len(expected.0.len());
    rows.0.extend(expected.0);
}
fn decisions(rows: &mut Loan) {
    use exact_diag::{Action, Fix};
    for i in 0..64 {
        let mut out = Outcome::default();
        let strict = i & 1 != 0;
        let mut d: Diagnostic = serde_json::from_value(
            json!({"id":"custom","class":"finding","severity":"warning","message":"m","doc":"d","related":[],"fixes":[],"consequences":[]}),
        )
        .unwrap();
        let mut fix = Fix::command("why", Applicability::None, ["exact", "a\nb"]);
        if i & 2 != 0 {
            d.fixes.push(fix.clone());
            fix.applicability = Applicability::MachineApplicable;
            fix.title = "first".into();
            d.fixes.push(fix);
            d.fixes.push(Fix {
                title: "empty".into(),
                applicability: Applicability::PossiblyWrong,
                action: Action::Command { argv: vec![] },
            });
        }
        if i & 4 != 0 {
            d.consequences
                .push(exact_cli::output_failed("stdout", "fail"))
        }
        if i & 8 != 0 {
            out.next.push(Next {
                argv: vec!["exact".into(), "a\nb".into()],
                why: "original".into(),
                applicability: Applicability::None,
            })
        }
        if i & 16 != 0 {
            d.consequences.push(exact_cli::internal("oops", None))
        }
        if i & 32 == 0 {
            out.findings.push(d)
        }
        let rec = case(0).receipt;
        let stock = Envelope::new(None, out.clone(), rec.clone(), strict);
        let adapter = render::finish(None, out.clone(), rec, strict);
        assert_eq!(
            serde_json::to_value(&stock).unwrap(),
            serde_json::to_value(&adapter).unwrap()
        );
        if [0, 1, 2, 3, 4, 6, 10, 18, 30, 32, 40].contains(&i) {
            let mut want = Loan(vec![]);
            want.word(stock.verdict as u32);
            want.word(stock.exit_code as u32);
            want.list(&stock.next, |w, x| {
                w.word(x.applicability as u32);
                w.string(&x.why);
                w.argv(&x.argv);
            });
            project(rows, 1 + strict as u32, render::decision_fields(&out), want);
        }
    }
}
