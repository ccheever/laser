use contract::{
    forma_params::{self, AppParams},
    forma_uses,
};
use exact_forma::Diagnostic;
use std::io::Write;

fn hex(s: &[u8]) -> String {
    s.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn capture(app: &AppParams) {
    let mut f = std::fs::File::create("extra.tsv").unwrap();
    for mut app in [app.clone(), app.clone(), app.clone()]
        .into_iter()
        .enumerate()
    {
        if app.0 == 1 {
            app.1.files.clear()
        }
        if app.0 == 2 {
            app.1 = AppParams::default()
        }
        let a = &app.1;
        let b = crate::loans::diagnostics(a);
        let pairs = crate::loans::pairs(a);
        let mut m =
            String::from("unknown param.f and line 268435458, line 536870911, line 536870912");
        for q in &a.tokens {
            m.push_str(" [");
            m.push_str(&q.token);
            m.push(']')
        }
        let shown = a.shown(&m);
        writeln!(
            f,
            "shown\t{}\t{}\t{}",
            hex(&pairs),
            hex(m.as_bytes()),
            hex(shown.as_bytes())
        )
        .unwrap();
        for line in [
            0,
            1,
            268435455,
            268435456,
            268435457,
            269484031,
            269484032,
            536870911,
            536870912,
            536870913,
            536870914,
            536870923,
            u32::MAX,
        ] {
            let mut d = Diagnostic {
                id: "test",
                line,
                col: 42,
                message: m.clone(),
            };
            let located = forma_params::located(&d, a, "d.forma".as_ref());
            let file = forma_params::relocate(&mut d, a);
            writeln!(
                f,
                "diag\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                hex(&b.0),
                line,
                d.line,
                d.col,
                file.as_ref().map_or("-".into(), |x| hex(x.as_bytes())),
                hex(shown.as_bytes()),
                hex(d.message.as_bytes()),
                hex(located.as_bytes())
            )
            .unwrap();
        }
    }
    for s in [
        "param.",
        "param",
        "param.name",
        "xparam.",
        "Param.name",
        "",
        "a",
        "param.é",
    ] {
        let mut ir = serde_json::json!({"tokens":[{"name":s}],"icons":[{"name":s}]});
        forma_params::hide(&mut ir);
        writeln!(
            f,
            "hide\t{}\t{}",
            hex(s.as_bytes()),
            ir["tokens"].as_array().unwrap().is_empty()
        )
        .unwrap();
    }
    let mut seed = 771u32;
    for i in 0..80 {
        let names = ["a", "b", "c", "d", "z", "é", "", "abc", "a", "xyz"];
        let table: Vec<_> = names
            .iter()
            .take(i % 11)
            .map(|&name| {
                let edges: Vec<_> = names
                    .iter()
                    .filter(|_| {
                        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                        seed % 5 == 0
                    })
                    .map(|n| n.to_string())
                    .collect();
                (name, edges)
            })
            .collect();
        let mut rows: Vec<_> = table.iter().map(|(n, e)| (*n, e.as_slice())).collect();
        let ab = vec!["b".to_string()];
        let bc = vec!["c".to_string()];
        if i == 0 {
            rows = vec![("a", &ab), ("b", &bc), ("d", &[])];
        }
        let token = if i == 0 { "c" } else { names[i % names.len()] };
        let expected = forma_uses::aliases(token, rows.iter().copied());
        let b = crate::loans::aliases(token, &rows);
        let answer: Vec<_> = expected
            .iter()
            .map(|s| rows.iter().position(|(k, _)| k == s).unwrap().to_string())
            .collect();
        writeln!(f, "alias\t{}\t={}", hex(&b.0), answer.join(",")).unwrap();
    }
}
