#[test]
fn capture_fe_css() {
    let mut rows = Vec::new();
    for raw in [
        "",
        "  ",
        "  red\t \nblue ",
        " !important ",
        "a !   IMPORTANT ",
        " !important!Important",
        "noimportant",
        "a!\u{2003}Important",
        "é!IMPORTANT!",
        "var(--ink)",
        "Var( --foo.bar, calc(1 + 2))",
        "var(--1)",
        "var(--a.)",
        "var(--x, )",
        "var(--x) + var(--y)",
        "var(--a\n, 'x)')",
        "xVar(",
        "var(--a b)",
        "var( --a, var(--b))",
        "light-dark( #000, #fff )",
    ] {
        let (v, flag) = importance(raw);
        rows.push((
            "fe_importance",
            raw.as_bytes().to_vec(),
            format!("{}{v}", flag as u8),
        ));
        let output = match value(raw) {
            Ok((v, note)) => format!("{}{v}", note.is_some() as u8),
            Err(e) => format!("E{e}"),
        };
        rows.push(("fe_css_value", raw.as_bytes().to_vec(), output));
    }
    for context in [
        vec![],
        vec![":ROOT"],
        vec!["html"],
        vec![" HTML ", ":root"],
        vec![".dark"],
        vec!["[theme]", "html"],
        vec!["body", ":root"],
        vec![" @MEDIA  (prefers-color-scheme:   dark) ", ":root"],
        vec!["html", "@media (prefers-color-scheme:dark)"],
        vec!["@media (prefers-color-scheme:dark)"],
        vec!["a long prelude with more than forty bytes outside"],
    ] {
        let encoded = crate::fe::packet(0, 0, &context);
        let result = scope(&context.into_iter().map(String::from).collect::<Vec<_>>());
        rows.push((
            "fe_scope",
            encoded,
            match result {
                Ok((dark, n)) => format!("{}{n}", dark as u8),
                Err(e) => format!("E{e}"),
            },
        ));
    }
    let marker = "// forma:import tokens.css";
    let tokens = [
        Token {
            name: "ink".into(),
            value: "#111111".into(),
            note: None,
            fixed: true,
        },
        Token {
            name: "paper".into(),
            value: "ink".into(),
            note: None,
            fixed: false,
        },
    ];
    for input in [
        "", "forma app\n", "forma t\n  \n\n", "forma t\ntheme \n",
        "forma t\r\n\r\ntheme\r\n    keep = #123\r\n\n// tail",
        "forma t\ntheme\n\n  // forma:import tokens.css\n  old = #aaa\n  // forma:end\n    z = ink\n",
        "// forma:import tokens.css\n// forma:end\n", "theme\n  // forma:import tokens.css",
        "theme\n// note\n  other = 5\n", "theme\n \t  indented\n  \n",
        "  theme\n  word\n", "theme\n // forma:import other\n // forma:end\n",
    ] {
        let data=crate::fe::packet(0,0,&[input,marker]);
        match without_block(input,marker) {
            Ok((base,at))=>{
                let index=at.map_or_else(||"N".to_string(),|n|n.to_string());
                rows.push(("fe_without",data,format!("{index}\n{base}")));
                for items in [&tokens[..],&tokens[..0]] {
                    let (body,line)=render(&base,at,marker,items);
                    rows.push(("fe_render_css",block_packet(&base,at,marker,items),format!("{line}\n{body}")));
                }
            }
            Err(reason)=>rows.push(("fe_without",data,format!("E{reason}"))),
        }
    }
    crate::fe::save("css.json", rows);
}
