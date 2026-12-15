#[test]
fn capture_fe_css() {
    let mut rows=Vec::new();
    for raw in ["", "  ", "  red\t \nblue ", " !important ", "a !   IMPORTANT ", " !important!Important", "noimportant","a!\u{2003}Important", "é!IMPORTANT!", "var(--ink)", "Var( --foo.bar, calc(1 + 2))","var(--1)", "var(--a.)","var(--x, )", "var(--x) + var(--y)", "var(--a\n, 'x)')", "xVar(", "var(--a b)", "var( --a, var(--b))", "light-dark( #000, #fff )"] {
        let (v,flag)=importance(raw);
        rows.push(("fe_importance",raw.as_bytes().to_vec(),format!("{}{v}",flag as u8)));
        let output=match value(raw) {
            Ok((v,note))=>format!("{}{v}",note.is_some() as u8),
            Err(e)=>format!("E{e}"),
        };
        rows.push(("fe_css_value",raw.as_bytes().to_vec(),output));
    }
    for context in [vec![],vec![":ROOT"],vec!["html"],vec![" HTML ",":root"],vec![".dark"],vec!["[theme]","html"],vec!["body",":root"],vec![" @MEDIA  (prefers-color-scheme:   dark) ",":root"],vec!["html","@media (prefers-color-scheme:dark)"],vec!["@media (prefers-color-scheme:dark)"],vec!["a long prelude with more than forty bytes outside"] ] {
        let encoded=crate::fe::packet(0,0,&context);
        let result=scope(&context.into_iter().map(String::from).collect::<Vec<_>>());
        rows.push(("fe_scope",encoded,match result {
            Ok((dark,n))=>format!("{}{n}",dark as u8),
            Err(e)=>format!("E{e}"),
        }));
    }
    crate::fe::save("css.json", rows);
}
