mod slot_vectors {
    use super::{Attr, Expr, File, Span};

    pub fn cases() {
        let file = contract_syntax::parse("style Tone\n  opacity = 0\n\nstyle Other\n  width = \"1px\"\n").unwrap();
        let span = Span::default();
        let key = |s: &str| Expr::Ident(s.into(), span);
        let attr = |name: &str| Attr {
            name: name.into(), value: Expr::Str("1px".into(), span), span, written: true,
        };
        for mask in 0..64 {
            let mut file = file.clone();
            if mask & 1 != 0 {
                let mut last = file.styles[0].clone();
                last.attrs = vec![attr("margin-top"), attr("font"), attr("width"), attr("width")];
                file.styles.push(last);
            }
            if mask & 2 != 0 { file.styles[1].attrs.clear(); }
            let own = [
                Attr { value: Expr::Ternary(Box::new(key("cond")), Box::new(key("Other")),
                    Box::new(key(if mask & 4 != 0 {"Absent"} else {"Tone"})), span),
                    ..attr("class") },
                attr(if mask & 8 != 0 {"margin"} else {"height"}),
                attr(if mask & 16 != 0 {"font"} else {"color"}),
                attr(if mask & 32 != 0 {"width"} else {":disabled width"}),
            ];
            let input = slot_input(&file, &own);
            let mut want = Vec::new();
            for (name, _) in super::classes(&own) {
                if let Some(style) = file.styles.iter().rev().find(|s| s.name == name) {
                    let kept = super::surviving(&style.attrs, &own);
                    want.extend(style.attrs.iter().filter(|a| a.name == "font" ||
                        kept.iter().any(|k| std::ptr::eq(*k, *a))));
                }
            }
            want.extend(&own);
            let expected: Vec<_> = want.iter().map(|a| input.attrs.iter()
                .position(|b| std::ptr::eq(*a,*b)).unwrap()).collect();
            println!("classes\t{:?}\t{:?}\t{:?}\t{:?}\t{expected:?}",
                input.styles, input.selected, input.descriptors, input.ids);
        }
    }
}
