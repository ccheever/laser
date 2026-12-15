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
    cascade_cases(&mut rows);
    crate::fe::save("css.json", rows);
}

fn cascade_answer(css: &str) -> String {
    let (tokens, refused) = read(css);
    let mut result = String::new();
    let mut row = |tag: u8, key: &str, value: &str| {
        result.push(tag as char);
        result.push_str(&crate::fe::width(key.len()));
        result.push_str(&crate::fe::width(value.len()));
        result.push_str(key);
        result.push_str(value);
    };
    for (key, why) in refused {
        row(4, &key, &why);
    }
    for token in tokens {
        row(
            token.note.is_some() as u8 + 2 * token.fixed as u8,
            &token.name,
            &token.value,
        );
    }
    result
}

fn cascade_cases(rows: &mut Vec<(&str, Vec<u8>, String)>) {
    let deep = format!(
        "{}:root{{--ink: red;}}{}",
        "a{\n".repeat(65),
        "}".repeat(65)
    );
    for css in [
        "",":root{}", "html{--first: red; --second: blue; --first: black}",
        ":root{--a:1;} html{--a:2;--b:3} :root{--a:4}",
        ":root{--a:red;--b:blue!important} html{--a:black ! IMPORTANT;--b:purple}",
        "body{--ab:1;--cd:2} .dark{--a:#333} :root {--1: #fff; --bad.:1; --a: ;--b:var(--a) + 2}",
        "@media(prefers-color-scheme:dark){:root{--a:1;}}",
        "@media (prefers-color-scheme:dark){:root{--a:1;--b:2;}}",
        ":root{--a:red;--b:green;--c:blue} @media (prefers-color-scheme: dark){:root{--a:red;--b:black;--c:var(--a, gray)}}",
        ":root{--a: 1 !important; --b: 2; --c:var(--a); --d:var(--b, green); --e:light-dark(x, y)} @media (prefers-color-scheme:dark){html{--a:2;--b:0!important}}",
        ":root{--a:blue;--b:green} @media (prefers-color-scheme:dark){:root{--a:var(--bad.) ;--b:var(--a) + 1}}",
        ":root{--b:var(--a,red);--a:red;--x:var(--a)} @media (prefers-color-scheme: dark){:root{--b:var(--a);--x:var(--a,blue)}}",
        ":root {\r\n--x:blue;--x: !important;--x: red;\n--a: 'x;y';--b: url(/* hi */); }",
        &deep
    ] {
        rows.push(("fe_cascade",css.as_bytes().to_vec(),cascade_answer(css)));
    }
}
