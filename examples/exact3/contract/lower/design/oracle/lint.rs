#[test]
fn design_tuple_measures() {
    let file = contract_syntax::parse("component App\n  view\n    text \"hello\"\n").unwrap();
    let d =
        forma::parse("forma t\n\ntheme\n  amount = #123456\n  ink = #234567\n  other = #345678\n")
            .unwrap();
    let mut f = forma::check_design(d, vocab_ref()).unwrap();
    for values in [vec![], vec![2], vec![2, 3, 2], vec![0, 0, 1, 0, 2]] {
        for (i, token) in f.tokens.iter_mut().enumerate() {
            if i == 1 {
                continue;
            }
            token.kind = forma::Kind::Number;
            token.values = values
                .iter()
                .map(|v| forma::Value::Number((v + i) as f64))
                .collect();
        }
        let mut cx = LowerCx::default();
        let _ = lint_scope_folded(&mut cx, &file, Some(&f));
        let mut texts = vec![String::new()];
        let mut rows = Vec::new();
        let mut css = Vec::new();
        for t in &f.tokens {
            let name = texts.len();
            texts.push(t.name.clone());
            for v in &t.values {
                let s = v.css();
                let id = texts.iter().position(|u| u == &s).unwrap_or_else(|| {
                    texts.push(s);
                    texts.len() - 1
                });
                css.push(id);
            }
            rows.extend([name, t.kind as usize, css.len()]);
        }
        let mut answer = Vec::new();
        let mut distinct = Vec::new();
        for (name, _, vals) in cx.measures {
            for v in vals {
                distinct.push(texts.iter().position(|s| *s == v).unwrap());
            }
            answer.extend([
                f.tokens.iter().position(|t| t.name == name).unwrap(),
                distinct.len(),
            ]);
        }
        println!(
            "DESIGN {}",
            serde_json::json!(["lint", rows, css, answer, distinct])
        );
    }
}
