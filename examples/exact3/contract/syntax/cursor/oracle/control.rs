use cs_capture::parser;

fn put(dst: &mut Vec<u8>, n: usize) {
    dst.extend(u32::try_from(n).unwrap().to_le_bytes());
}
fn block(s: &str, required: bool, dst: &mut Vec<u8>) {
    let (status, pos, seq, items, events, reason) = parser::block_capture(s, required);
    put(dst, s.len());
    dst.extend(s.as_bytes());
    for x in [
        required as usize,
        status as usize,
        pos,
        seq as usize,
        items.len(),
        events.len(),
    ] {
        put(dst, x);
    }
    for id in items {
        put(dst, id);
    }
    for e in events {
        for x in e {
            put(dst, x as usize);
        }
    }
    text(dst, &reason);
}

fn diagnostics(s: &str, dst: &mut Vec<u8>) {
    let (lex, inputs) = parser::diagnostic_streams(s);
    let output = contract_syntax::parse_source_partial_raw(s, 0)
        .err()
        .map(|p| p.errors)
        .unwrap_or_default();
    assert!(inputs.len() < 128);
    put(dst, lex);
    put(dst, inputs.len());
    put(dst, output.len());
    for e in &inputs {
        put(dst, e.span.line as usize);
        put(dst, e.span.col as usize);
        put(dst, contract_syntax::migrate::is_retired(e.id) as usize);
    }
    let mut used = vec![false; inputs.len()];
    for e in output {
        let id = inputs
            .iter()
            .enumerate()
            .position(|(i, x)| {
                !used[i]
                    && x.id == e.id
                    && x.message == e.message
                    && (x.span.line, x.span.col, x.span.end_col, x.span.source_id)
                        == (e.span.line, e.span.col, e.span.end_col, e.span.source_id)
            })
            .unwrap();
        used[id] = true;
        put(dst, id);
    }
}
fn main() {
    intervals();
    branches();
    matches();
    statements();
    nodes();
    signatures();
    literals();
    file_close();
    resolve_calls();
    margin_values();
    arguments();
    declarations();
    expectations();
    names();
    uses();
    let mut blocks = vec![];
    let mut errors = vec![];
    let mut nb = 0;
    let mut ne = 0;
    for s in [
        "body",
        "body:",
        "body\nnext",
        "body {}\n",
        "body: x\n",
        "body:\n  a\n  b\nc\n",
        "body:\n  /- x\n",
        "body:\n  /- if\n",
        "body:\n  /- 1\n",
        "body\n  a\n  /- b\n  c\n",
        "body:x",
        "body:\n  a b\n",
        "body:\n  /- a\n  /- b\n",
        "body\n  a; b; c\n",
        "body:\n  /- b\n  a\n  if\n",
    ] {
        for required in [true, false] {
            block(s, required, &mut blocks);
            nb += 1;
        }
    }
    for s in [
        "",
        "fn foo()\n",
        "a\nb\nc\n",
        "foo \t\t#\ncomponent A\n",
        "component a\n  view\n    a $\n",
        "fn f() = 0\n$\n",
        "x\ny\nx $\n",
        "$\n$\n@} \n",
        "component App\n  view\n    text \"ok\"\n",
    ] {
        diagnostics(s, &mut errors);
        ne += 1;
    }
    for n in [19, 20, 21, 30] {
        diagnostics(&format!("$x\n{}", "bogus\n".repeat(n)), &mut errors);
        diagnostics(
            &format!(
                "!\n{}\n$\n",
                "fn f(x: string) -> string = trim(x)\n".repeat(n)
            ),
            &mut errors,
        );
        ne += 2;
    }
    let mut seed = 0x9aca_3312u32;
    for _ in 0..48 {
        let mut src = String::from("body:\n");
        let mut bad = String::new();
        for _ in 0..1 + seed % 5 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let k = (seed >> 16) as usize;
            src.push_str(
                [
                    "  a\n",
                    "  /- b\n",
                    "  c\n",
                    "  x; y\n",
                    "  /- else\n",
                    "  1\n",
                    "  /- x; y\n",
                ][k % 7],
            );
            bad.push_str(
                [
                    "bad\n",
                    "fn x(\n",
                    "$\n",
                    "\tfoo\n",
                    "@\n",
                    "component X\n",
                    "use\n",
                    "view \n",
                    "xx λ\n",
                ][k % 9],
            );
        }
        block(&src, seed & 1 == 1, &mut blocks);
        diagnostics(&bad, &mut errors);
        nb += 1;
        ne += 1;
    }
    std::fs::write("blocks.bin", &blocks).unwrap();
    std::fs::write("errors.bin", &errors).unwrap();
    println!("{nb} block vectors, {ne} diagnostic vectors");
}

fn text(out: &mut Vec<u8>, s: &str) {
    put(out, s.len());
    out.extend(s.as_bytes());
}
fn spans(out: &mut Vec<u8>, s: contract_syntax::Span) {
    for x in [s.line, s.col, s.end_col, s.source_id] {
        put(out, x as usize);
    }
}
fn use_decl(s: &str, out: &mut Vec<u8>) {
    text(out, s);
    match contract_syntax::parse_source_partial_raw(s, 29) {
        Ok(f) => {
            assert_eq!(f.uses.len(), 1);
            let d = &f.uses[0];
            put(out, 0);
            spans(out, d.span);
            text(out, &d.path);
            put(out, d.names.len());
            for n in &d.names {
                spans(out, n.span);
                text(out, &n.name);
                text(out, n.alias.as_deref().unwrap_or(""));
            }
        }
        Err(p) => {
            let first = &p.errors[0];
            let status = match first.id {
                "syntax-expected" => 8,
                "syntax-expected-name" if first.message.contains(" is reserved") => 9,
                "syntax-expected-name" => 10,
                "syntax-expected-newline" => 11,
                "syntax-expected-path" => 14,
                "contract-no-imports" => 15,
                x => panic!("{s:?} {x}"),
            };
            put(out, status);
            spans(out, first.span);
        }
    }
}
fn uses() {
    let mut dst = vec![];
    let mut count = 0;
    for name in [
        "A",
        "One, Two",
        "First as Foo, Second as Bar",
        "A as B",
        "Card as UiCard",
    ] {
        for path in [
            "",
            ".",
            "./a",
            "./a.contract",
            "../file.contract",
            "../foo.ts",
            "./file.tsx",
            "foo.js",
            "foo.mjs",
            "foo.cjs",
            "foo.json",
            "foo.ts",
            "exact:key",
            "pkg",
            "..",
            "x.contract",
            "../a.contract.js",
            "./🔥.contract",
        ] {
            use_decl(&format!("use {name} from \"{path}\"\n"), &mut dst);
            count += 1;
        }
    }
    for s in [
        "use",
        "use if",
        "use x as",
        "use x as for",
        "use x from 3",
        "use x here",
        "use x from \"a\" b",
        "use x, 1",
        "use x as if from \"x\"",
    ] {
        use_decl(s, &mut dst);
        count += 1;
    }
    std::fs::write("uses.bin", dst).unwrap();
    println!("{count} use vectors");
}

fn names() {
    let mut dst = vec![];
    let mut count = 0;
    let mut add = |s: &str, mode: usize| {
        let (msg, pos) = parser::name_capture(s, mode);
        text(&mut dst, s);
        put(&mut dst, mode);
        put(&mut dst, pos);
        text(&mut dst, &msg);
        count += 1;
    };
    for s in [
        "",
        "t interval=1000 running=on tick=step",
        "tick - 3 every + 4 when . active",
        "t every 1.50 when on then step",
        "tick",
        "every=0.25 every=2",
        "run=\"s\"",
        "ms 2 period 3 if x active y onTick z",
        "do call",
        "interval=0.000001 enabled 0 then 100",
    ] {
        add(s, 0);
        add(s, 1);
    }
    for s in [
        ": T =",
        ": option<action(abc, num)>",
        ": list[32] persist",
        "as foo",
        "as T?",
        "as A<B, C> = x",
        "as T[2.00]",
        "as 5.0001",
        "persist",
        "as",
        "x",
    ] {
        for mode in 2..8 {
            add(s, mode);
        }
    }
    for op in [
        "?", ":", "+", "-", "*", "/", "%", "&&", "||", "==", "!=", "<", "<=", ">", ">=", "and",
        "or", "not", "=", "x", "123", "text",
    ] {
        add(&format!("x\n  {op} y\n"), 8);
    }
    for s in ["x\n", "x 2", "x\n  y", "x + 3"] {
        add(s, 9);
    }
    for s in [
        "apple.when=x",
        "web . w = 3",
        "android.name=hello",
        "windows.x.y=2",
        "linux.y=z",
        "x.y=z",
        "web.x",
        "apple.x == 1",
    ] {
        add(s, 10);
    }
    std::fs::write("names.bin", dst).unwrap();
    println!("{count} name vectors");
}

fn expectations() {
    let mut dst = vec![];
    let mut count = 0;
    for s in [
        "",
        ":",
        "from",
        "some",
        "none",
        "other",
        "if",
        "false",
        "_",
        "=",
        "==",
        "(",
        "\"xy\"",
        "\x60raw\x60",
        "0",
        "0.25",
        "2.500",
        "3px",
        "10.25ms",
        "100%",
    ] {
        for mode in 0..7 {
            expected(s, mode, &mut dst);
            count += 1;
        }
    }
    for (s, m) in [
        ("action(", 7),
        ("x(", 7),
        ("a\n  foo", 8),
        ("a\nb", 8),
        ("a\n", 7),
    ] {
        expected(s, m, &mut dst);
        count += 1;
    }
    std::fs::write("expected.bin", &dst).unwrap();
    println!("{count} expectation vectors");
    dst.clear();
    count = 0;
    for names in [
        "a",
        "a b",
        "a aa",
        "a b c b",
        "a b a b",
        "a a b a",
        "x.y x x.y",
        "α β α",
        "name Name",
        "name NAME name",
    ] {
        let words = names.split(' ').collect::<Vec<_>>();
        let (line, msg, dup) = parser::duplicates_capture(&words);
        put(&mut dst, words.len());
        for w in words {
            text(&mut dst, w);
        }
        put(&mut dst, line as usize);
        text(&mut dst, &msg);
        text(&mut dst, &dup);
        count += 1;
    }
    std::fs::write("dups.bin", dst).unwrap();
    println!("{count} duplicate vectors");
}
fn expected(s: &str, mode: usize, dst: &mut Vec<u8>) {
    let (pos, id, msg) = parser::expectation_capture(s, mode);
    text(dst, s);
    put(dst, mode);
    put(dst, pos);
    text(dst, &id);
    text(dst, &msg);
}

fn declarations() {
    let mut inputs: Vec<String> = [
        "",
        ";",
        "/-",
        "/- /-",
        "/- ;\n",
        "a b\nc d\n",
        "timeline t",
        "timeline t\ntimeline t\n",
        "/- timeline x\ntimeline x\n",
        "timeline x\n/- /- timeline x\ntimeline y\n",
        "timeline x = 1\ntimeline y\n",
        "timeline when\n",
        "timeline 4\n",
        "bogus x\n  ignored y\ntimeline ok\n",
        "timeline\n  + 2\n",
        "shape Thing\n",
        "enum Foo\n  Bar\n",
        "42\n",
        "use A, B as C from \"file.js\"\ntimeline t\n",
        "use Name from \"./file.contract\"\n",
        "use A as B from invalid\n",
        "use x\n",
        "use if from \"foo\"\n",
        "/- use a from \"./x\"\n",
        "/- bogus y\ntimeline z\n",
        "timeline T\n/- use Y from \"pkg\"\ntimeline T\n",
        "timeline t\n  + 3\ntimeline u\n",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    for n in [19, 20, 21] {
        inputs.push(format!("{}timeline last\n", "bad name\n".repeat(n)));
    }
    let mut seed = 0x71a6_8ee1u32;
    for _ in 0..40 {
        let mut s = String::new();
        for _ in 0..1 + seed % 6 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push_str(
                [
                    "timeline x\n",
                    "timeline y\n",
                    "/- timeline x\n",
                    "bad decl\n",
                    "shape Foo\n",
                    "use a as B from \"stuff\"\n",
                    "enum foo\n",
                    "timeline x extra\n",
                    "use a from 1\n",
                    "/- /- timeline x\n",
                    ";\n",
                    "timeline\n",
                ][(seed >> 16) as usize % 12],
            );
        }
        inputs.push(s);
    }
    let mut out = vec![];
    for s in &inputs {
        for recover in [true, false] {
            let (result, pos, events) = parser::declaration_capture(s, recover);
            let (file, errors, hidden) = match result {
                Ok(file) => (Some(file), vec![], vec![]),
                Err(p) => (p.file.map(|f| *f), p.errors, p.hidden),
            };
            if recover {
                let public = contract_syntax::parse_source_partial_raw(s, 0);
                let (kept, refused) = match public {
                    Ok(_) => (true, vec![]),
                    Err(p) => (p.file.is_some(), p.errors),
                };
                assert_eq!(kept, file.is_some(), "{s:?}");
                assert_eq!(refused.len(), errors.len(), "{s:?}");
                for (a, b) in refused.iter().zip(&errors) {
                    assert_eq!(
                        (a.id, &a.message, a.span.line, a.span.col),
                        (b.id, &b.message, b.span.line, b.span.col)
                    );
                }
            }
            let begin = out.len();
            put(&mut out, 0);
            text(&mut out, s);
            for n in [
                recover as usize,
                pos,
                file.is_some() as usize,
                errors.len(),
                hidden.len(),
                events.len(),
            ] {
                put(&mut out, n);
            }
            for e in errors {
                let status = match e.id {
                    "syntax-expected" => 8,
                    "syntax-expected-name" if e.message.contains(" is reserved") => 9,
                    "syntax-expected-name" => 10,
                    "syntax-expected-newline" => 11,
                    "syntax-expected-path" => 14,
                    "contract-no-imports" => 15,
                    "syntax-expected-declaration" => 18,
                    "syntax-legacy-shape" => 19,
                    "syntax-legacy-enum" => 20,
                    "syntax-duplicate-declaration" => 21,
                    id => panic!("{s:?} {id}"),
                };
                put(&mut out, status);
                for n in [e.span.line, e.span.col, e.span.end_col, e.span.source_id] {
                    put(&mut out, n as usize);
                }
                text(&mut out, &e.message);
            }
            for h in hidden {
                text(&mut out, &h.kind);
                text(&mut out, &h.name);
            }
            for row in events {
                for n in row {
                    put(&mut out, n as usize);
                }
            }
            if let Some(f) = file {
                put(&mut out, f.uses.len());
                put(&mut out, f.timelines.len());
                for timeline in f.timelines {
                    text(&mut out, &timeline.name);
                    let name = f.names.names[&timeline.span];
                    for span in [timeline.span, name] {
                        for n in [span.line, span.col, span.end_col, span.source_id] {
                            put(&mut out, n as usize);
                        }
                    }
                }
            }
            let size = u32::try_from(out.len() - begin - 4).unwrap();
            out[begin..begin + 4].copy_from_slice(&size.to_le_bytes());
        }
    }
    std::fs::write("declarations.bin", out).unwrap();
    println!("{} declaration vectors", inputs.len() * 2);
}

fn arg_span(out: &mut Vec<u8>, s: cs_capture::Span) {
    for x in [s.line, s.col, s.end_col, s.source_id] {
        put(out, x as usize);
    }
}
fn arguments() {
    use cs_capture::Expr;
    let mut out = vec![];
    let mut inputs: Vec<String> = [
        "()",
        "(1)",
        "(a=1)",
        "(a.b=1)",
        "(a . b . c = 2)",
        "(if=1,)",
        "(apple.value=3, 1, 2)",
        "(1, x=2, a.b.c=3,)",
        "(apple.if=1)",
        "(a: 1)",
        "(if: 1)",
        "(x=1, y: 2)",
        "(a=1 2)",
        "(1 b.c=2)",
        "(a.b=2",
        "(1",
        "(a.b=1, c.d=2, a.b=3)",
        "(web.key=2,\n android.x=3)",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    let mut seed = 0x8219_1077u32;
    for _ in 0..40 {
        let mut s = String::from("(");
        for i in 0..1 + seed % 6 {
            if i != 0 {
                s.push_str(", ");
            }
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push_str(
                ["", "x=", "a.b=", "one . two . three =", "none=", "a . if="]
                    [(seed >> 16) as usize % 6],
            );
            s.push_str(&(seed % 100).to_string());
        }
        if seed & 1 == 1 {
            s.push(',');
        }
        s.push(')');
        inputs.push(s);
    }
    for s in &inputs {
        let (result, pos, last, ranges) = parser::args_capture(s);
        text(&mut out, s);
        put(&mut out, pos);
        put(&mut out, last);
        put(&mut out, ranges.len());
        for (a, b) in ranges {
            arg_span(&mut out, a);
            arg_span(&mut out, b);
        }
        match result {
            Err(e) => {
                put(
                    &mut out,
                    match e.id {
                        "syntax-named-argument" => 25,
                        "syntax-expected" => 8,
                        id => panic!("{s:?} {id}"),
                    },
                );
                arg_span(&mut out, e.span);
                text(&mut out, &e.message);
            }
            Ok(args) => {
                put(&mut out, 0);
                put(&mut out, args.len());
                for arg in args {
                    put(&mut out, parser::arg_position(&arg) as usize);
                    arg_span(&mut out, arg.span());
                    let number = if let Expr::NamedArg(key, value, _) = arg {
                        text(&mut out, &key);
                        *value
                    } else {
                        text(&mut out, "");
                        arg
                    };
                    let Expr::Number(n, _) = number else {
                        panic!("{s:?}")
                    };
                    out.extend(n.to_le_bytes());
                }
            }
        }
    }
    std::fs::write("args.bin", out).unwrap();
    println!("{} argument vectors", inputs.len());
    let mut out = vec![];
    let cases = [
        "else",
        "else\n",
        "else thing",
        "else if",
        "else =",
        "else\n  y\n",
        "else 4",
        "else {",
        "else:",
    ];
    for s in cases {
        text(&mut out, s);
        let (pos, error) = parser::after_else_capture(s);
        put(&mut out, pos);
        if let Some(e) = error {
            assert_eq!(e.id, "syntax-expected-newline");
            text(&mut out, &e.message);
        } else {
            text(&mut out, "");
        }
    }
    std::fs::write("after_else.bin", out).unwrap();
    println!("{} else vectors", cases.len());
}

fn margin_values() {
    let mut out = vec![];
    let mut count = 0;
    let mut multi = 0;
    for sep in ["\n", "\r\n"] {
        for attr in ["margin", "margin-top", "margin-bottom"] {
            for value in [
                "-8",
                "- 40",
                "0",
                "1e-3",
                "\"β\"",
                "(1 + 2)",
                "(1 +\n      2)",
                "(\n      1 +\n      2\n    )",
                "[1,\n     2]",
                "get(a,\n        b)",
            ] {
                let s = format!("component App\n  view\n    text \"£\" {attr}={value} width=8\n")
                    .replace('\n', sep);
                let ranges = parser::margin_capture(&s);
                let public = contract_syntax::parse_source_partial_raw(&s, 47);
                let f = match public {
                    Ok(f) => f,
                    Err(p) => *p.file.unwrap_or_else(|| panic!("{s:?} {:?}", p.errors)),
                };
                assert_eq!(ranges.len(), 1, "{s:?}");
                let (owner, start, end) = ranges[0];
                let key = contract_syntax::Span::at(
                    owner.line,
                    owner.col,
                    owner.end_col,
                    owner.source_id,
                );
                let (span, value) = &f.names.margin_values[&key];
                text(&mut out, &s);
                arg_span(&mut out, start);
                arg_span(&mut out, end);
                spans(&mut out, *span);
                text(&mut out, value);
                count += 1;
                multi += usize::from(start.line != end.line);
            }
        }
    }
    assert!(multi > 0);
    std::fs::write("margins.bin", out).unwrap();
    println!("{count} margin vectors, {multi} multiline");
    let mut out = vec![];
    for word in ["if", "for", "when", "IF", "iffy", ""] {
        let (err, (start, end, replacement)) = parser::retired_capture(word);
        assert_eq!(err.id, "syntax-view-keyword");
        text(&mut out, word);
        text(&mut out, &err.message);
        arg_span(&mut out, err.span);
        arg_span(&mut out, start);
        arg_span(&mut out, end);
        text(&mut out, &replacement);
    }
    std::fs::write("retired.bin", out).unwrap();
    println!("6 retired view vectors");
}

fn resolve_calls() {
    let mut out = vec![];
    let mut count = 0;
    for name in ["trim", "length", "lengths", "startsWith"] {
        for flags in 0..32 {
            let method = flags & 16 != 0;
            let in_block = flags & 8 != 0;
            let host = flags & 4 != 0;
            let hidden = flags & 2 != 0;
            let declared = flags & 1 != 0;
            let (errors, deferred, edits) =
                parser::resolve_capture(name, declared, hidden, host, in_block, method);
            assert!(errors.len() + deferred.len() <= 1);
            let (mode, message) = if let Some(e) = errors.first() {
                let mode = match e.id {
                    "syntax-method-form" => 1,
                    "syntax-method-shadowed" => 2,
                    id => panic!("{id}"),
                };
                (mode, e.message.as_str())
            } else if let Some(d) = deferred.first() {
                assert_eq!(d.name, name);
                assert_eq!(d.in_block, in_block);
                assert_eq!(
                    d.error.id,
                    if d.if_action {
                        "syntax-method-shadowed"
                    } else {
                        "syntax-method-form"
                    }
                );
                (if d.if_action { 4 } else { 3 }, d.error.message.as_str())
            } else {
                (0, "")
            };
            if !edits.is_empty() {
                assert_eq!(edits, ["first", "second"]);
            }
            text(&mut out, name);
            put(&mut out, flags);
            put(&mut out, mode);
            put(&mut out, edits.len());
            text(&mut out, message);
            count += 1;
        }
    }
    std::fs::write("resolve.bin", out).unwrap();
    println!("{count} resolution vectors");
}

fn file_close() {
    let mut out = vec![];
    let mut count = 0;
    for n in [0, 1, 2, 3, 7, 19, 20, 21, 37, 63, 79] {
        for retired in [false, true] {
            for seed in 0..3 {
                let mut input = Vec::new();
                for i in 0..n {
                    let line = 1 + (n - i + seed) % (2 + seed);
                    let col = 1 + (7 * i + seed) % 5;
                    input.push(parser::SyntaxError {
                        id: if retired && i + 1 == n {
                            "syntax-method-form"
                        } else {
                            "syntax-expected"
                        },
                        span: cs_capture::Span::point(line, col),
                        message: i.to_string(),
                    });
                }
                let errors = parser::close_capture(input.clone());
                put(&mut out, input.len());
                put(&mut out, errors.len());
                for e in &input {
                    put(&mut out, e.span.line as usize);
                    put(&mut out, e.span.col as usize);
                    put(&mut out, contract_syntax::migrate::is_retired(e.id) as usize);
                }
                for e in errors {
                    put(&mut out, e.message.parse().unwrap());
                }
                count += 1;
            }
        }
    }
    std::fs::write("closing.bin", out).unwrap();
    println!("{count} file close vectors");
}

fn literals() {
    let mut out = vec![];
    let mut cases = vec![
        "".to_owned(), ";".into(), "}".into(), "x=2; y=3".into(),
        "x=1 y=2 z=true".into(), "height=12 width=5 other".into(),
        "opacity=1.25 width=10zz".into(), "1".into(), "key".into(),
        "x=false x=true".into(), "x:".into(), "x: \"a\\nb\"".into(),
        "x: \"é\"".into(), "x: \"\\\"a\\\"\"".into(), "x: 0.125".into(),
        "x: compute".into(), "value=2 }".into(), "color=1\nwidth=2".into(),
    ];
    for key in ["width", "other", "animation-timeline", "animationTimeline", "animationTimelinE"] {
        for value in ["true", "false", "0", "3.125", "\"abc\"", "progress", "none", "1foo", "0.25unrecognized"] {
            cases.push(format!("{key}={value}"));
        }
    }
    let mut count = 0;
    for context in ["style", "keyframes"] {
        for s in &cases {
            let (end, result) = parser::literal_capture(s, context);
            text(&mut out, s);
            text(&mut out, context);
            put(&mut out, end);
            match result {
                Ok(rows) => {
                    put(&mut out, 0);
                    put(&mut out, rows.len());
                    for row in rows {
                        for word in row {
                            put(&mut out, word);
                        }
                    }
                }
                Err(e) => {
                    let code = match e.id {
                        "syntax-expected-attr" => 28,
                        "contract-style-literal" => 30,
                        "syntax-unquoted-length" => 31,
                        _ => panic!("{s:?} {e:?}"),
                    };
                    put(&mut out, code);
                    arg_span(&mut out, e.span);
                    text(&mut out, &e.message);
                }
            }
            count += 1;
        }
    }
    std::fs::write("literals.bin", out).unwrap();
    println!("{count} literal line vectors");
}

fn signatures() {
    let mut out = vec![];
    let mut count = 0;
    for action in [true, false] {
        let (word, tail) = if action { ("action", "") } else { ("fn", " -> number = 1") };
        let mut cases = vec![
            format!("{word}"), format!("{word} if"), format!("{word} 0"),
            format!("{word} doIt"),
        ];
        for args in [
            "", "x", "x: number", "x: string,", "a: bool, b: number",
            "x: number, x: string", "x: number, xx: string, x: bool",
            "x: number, X: number,", "if: number", "1", ",", "x: number,,",
            "x: number y: bool", "x 1", "a: number,b,c: string", "x, y, x",
            "a: number, b: number, c: number, d: string",
        ] {
            cases.push(format!("{word} doIt({args}){tail}"));
        }
        if action {
            for s in ["action doIt writes x", "action save(x) writes x", "action run(y: number) writes"] {
                cases.push(s.into());
            }
        } else {
            for s in ["fn get()", "fn get(): number = 1", "fn get(x: number): number = 1",
                      "fn get(x: number) = 1", "fn get() -> number {}", "fn get() -> number",
                      "fn get() -> number:", "fn get() -> number =\n  1\n",
                      "fn get() -> number:\n  1\n"] {
                cases.push(s.into());
            }
        }
        for src in cases {
            let (end, result) = parser::signature_capture(&src, action);
            text(&mut out, &src);
            put(&mut out, action as usize);
            put(&mut out, end);
            match result {
                Ok(rows) => {
                    text(&mut out, "");
                    put(&mut out, rows.len());
                    for [head, typed] in rows {
                        put(&mut out, head);
                        put(&mut out, typed);
                    }
                }
                Err(e) => {
                    text(&mut out, e.id);
                    arg_span(&mut out, e.span);
                    text(&mut out, &e.message);
                }
            }
            count += 1;
        }
    }
    std::fs::write("signatures.bin", out).unwrap();
    println!("{count} signature vectors");
}

fn nodes() {
    let mut out = vec![];
    let mut count = 0;
    let mut seen = std::collections::BTreeSet::new();
    let mut cases = vec![
        "", ":", ":disabled", ": if", "1", "3ms", "\"s\"", "true=2", "children",
        "children x", "children if", "children\nnext", "children=", "name = 1",
        "apple.icon=1", "web.a=2", "android.name=3", "windows.value=x", "linux.key=1",
        "provide", "provide value", "provide 0", "provide=value", "empty", "?", "@header",
        "@rows:\n  empty\n", "/- empty", "with style():\n  empty\n",
        "if true:\n  empty\n", "when false:\n  empty\n", "for x in xs key=x.id:\n  empty\n",
        "each x in xs key=x.id:\n  empty\n", "match x:\n  case some(y):\n    empty\n  case none:\n    empty\n",
        "else", "case", "else=1", "map()", "filter(x)", "xs.map()", "xs.filter()",
        "xs.forEach()", "X.map", "apple.map=3", "column", "A()", "Zed()", "a", "z",
        "_node", "map", "filter", "provideX", "with", "forEach", "A=1", "1.5",
    ];
    let mut seed = 0xac31_u32;
    let mut generated = Vec::new();
    for _ in 0..24 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let name = format!("item{seed}");
        generated.push(match seed % 4 {
            0 => format!("{name}=true"),
            1 => format!("{name}.filter("),
            2 => format!("provide {name}"),
            _ => format!("X{name}()"),
        });
    }
    cases.extend(generated.iter().map(String::as_str));
    for (src, depth) in cases.into_iter().map(|s| (s, 0)).chain([
        ("children", 255), ("children", 256), ("apple.a=x", 256), ("?", 257),
        ("else", 255), ("provide", 255), ("Box()", 255),
    ]) {
        let (continued, end, result) = parser::node_capture(src, depth);
        text(&mut out, src);
        put(&mut out, depth);
        put(&mut out, continued as usize);
        match result {
            Ok(request) => {
                seen.insert(request);
                put(&mut out, request);
                if request == 3 { put(&mut out, end); }
            }
            Err(e) => {
                put(&mut out, 0);
                put(&mut out, end);
                text(&mut out, e.id);
                arg_span(&mut out, e.span);
                text(&mut out, &e.message);
            }
        }
        count += 1;
    }
    assert!(seen.into_iter().eq(1..=13));
    std::fs::write("nodes.bin", out).unwrap();
    println!("{count} node vectors");
}

fn statements() {
    let mut cases = vec![
        "", "0", "true", "none", "a", "a;", "a }", "a 1", "x.y()", "two-part.go()",
        "two-part.go", "two-part.", "two-part.if", "two-part.x y", "x = 1", "x=2; y=1",
        "x = 2 }", "x = 3 4", "run()", "run(5)", "run() other", "let x=4", "let x 4",
        "send a=source()", "send a=source(1)", "send a 3", "send if=source()",
        "if true:\n  x = 1\n", "match x:\n  case some(y):\n    z = 2\n  case none:\n    z = 3\n",
        "more x;", "refresh a }", "retry r other", "write = 1", "write()", "let if = 1",
    ].into_iter().map(|s| (s.to_string(),0)).collect::<Vec<_>>();
    for word in ["let","send","refresh","retry","more"] {
        for tail in ["", "()", "=1", " if", " x", " 5", ";", " extra = 1"] {
            cases.push((format!("{word}{tail}"),0));
        }
    }
    for depth in [62, 63, 64, 65] {
        for s in ["let x=1","refresh name","a","foo-bar.call()"] {
            cases.push((s.into(),depth));
        }
    }
    let mut seed = 7981_u32;
    for _ in 0..24 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let keyword = ["let","retry","send","more","refresh","post"][seed as usize % 6];
        let tail = ["", "()", " = 1", " bad"][(seed >> 7) as usize % 4];
        cases.push((format!("{keyword}{seed}{tail}"),0));
    }
    let mut out = vec![];
    let mut seen = std::collections::BTreeSet::new();
    for (src,depth) in &cases {
        let (end, result) = parser::statement_capture(src, *depth);
        text(&mut out, src);
        put(&mut out, *depth);
        put(&mut out, end);
        match result {
            Ok((tag,name,span)) => {
                seen.insert(tag);
                text(&mut out, "");
                put(&mut out, tag);
                text(&mut out, &name);
                arg_span(&mut out, span);
            }
            Err(e) => {
                text(&mut out, e.id);
                text(&mut out, &e.message);
                arg_span(&mut out, e.span);
            }
        }
    }
    assert!(seen.into_iter().eq(0..=8));
    std::fs::write("statements.bin", out).unwrap();
    println!("{} statement vectors", cases.len());
}

fn branches() {
    let mut cases = vec![
        "if x:", "if x", "if x {", "if x other", "if x:\n  /- a=1\n",
        "if x:\n  a=1\n  b=2\n", "if x:\n  a=1\n  /- b=2\n",
        "if x:\n  a=1\nelse:\n  b=1\n  c=3\n",
    ].into_iter().map(|s| (s.to_string(),0)).collect::<Vec<_>>();
    for middle in ["", "elif y:\n  b=2\n", "elif y:\n  b=2\nelif z:\n  c=3\n"] {
        for tail in [
            "", "after()", "else", "else:", "else {\n", "else if y:", "else when z:",
            "else x", "else:\n  y=1\n", "else\n  q=2\n", "elif z:", "elif z {",
            "/- else:\n  x=1\n", "/- else", "/- else if z:\n  x=1\n",
            "/- else {\n", "/- notElse\n", "else:\n  /- z=1\n",
        ] {
            cases.push((format!("if x:\n  a=1\n{middle}{tail}"),0));
        }
    }
    for depth in [60,61,62,63,64] {
        for tail in ["","elif y:\n  b=2\n","elif y:\n  b=2\nelif z:\n  c=3\n",
                     "else:\n  x=2\n","/- else:\n  z=3\n"] {
            cases.push((format!("if x:\n  a=1\n{tail}"),depth));
        }
    }
    let mut out = vec![];
    for (src,depth) in &cases {
        let (end, disabled, result) = parser::branch_capture(src, *depth);
        text(&mut out, src);
        for n in [*depth, end, disabled] { put(&mut out,n); }
        match result {
            Ok(rows) => {
                text(&mut out,"");
                put(&mut out,rows.len());
                for row in rows {
                    for n in row { put(&mut out,n); }
                }
            }
            Err(e) => {
                text(&mut out,e.id);
                text(&mut out,&e.message);
                arg_span(&mut out,e.span);
            }
        }
    }
    println!("{} branch vectors",cases.len());
    std::fs::write("branches.bin",out).unwrap();
}

fn matches() {
    let mut cases = vec![];
    for suffix in ["", ":", " x", " {", ":\n  case", ":\n  case bad",
                   ":\n  /- case Red:", ":\n  /- case some(x):", ":\n  /- none:",
                   ":\n  case 1", ":\n  case some", ":\n  some(",
                   ":\n  some(x", ":\n  some()", ":\n  some(if)",
                   ":\n  some(x):\n    /- a=1\n  none:"] {
        cases.push((format!("match x{suffix}"), 0));
    }
    for arm in ["some(v)", "none", "Active", "_", "\"a\""] {
        for tail in ["",":"," {"," other",":\n    a=1\n",":\n    a=1\n    b=2\n"] {
            cases.push((format!("match x:\n  case {arm}{tail}"), 0));
        }
    }
    for (a,b) in [("some(v)","none"),("none","some(w)"),("some(a)","some(b)"),
                  ("none","none"),("Blue","Red"),("Red","_"),("none","bad"),
                  ("some(x)","42"),("\"up\"","\"down\"")] {
        for (prefix,mid) in [("",""), ("case ","case "),("/- case ","case "),("case ","/- ")] {
            cases.push((format!("match x:\n  {prefix}{a}:\n    a=1\n  {mid}{b}:\n    b=2\n"),0));
        }
    }
    for depth in [62,63,64] {
        for arms in ["some(x):\n    a=1\n  none:", "none:\n  some(x):", "A:\n    a=1\n"] {
            cases.push((format!("match x:\n  {arms}\n"),depth));
        }
    }
    let mut out = vec![];
    for (src, depth) in &cases {
        let (multi,end,disabled,binder,result) = parser::match_capture(src,*depth);
        text(&mut out, src);
        for n in [*depth, multi as usize, end, disabled, binder] { put(&mut out,n); }
        match result {
            Ok((name,rows)) => {
                text(&mut out,"");
                text(&mut out,&name);
                for n in rows { put(&mut out,n); }
            }
            Err(e) => {
                text(&mut out,e.id);
                text(&mut out,&e.message);
                arg_span(&mut out,e.span);
            }
        }
    }
    println!("{} match vectors",cases.len());
    std::fs::write("matches.bin",out).unwrap();
}

fn intervals() {
    let mut out = vec![];
    let mut total = 0;
    let mut emitted = 0;
    for src in ["", " ", "\n\n", "a", "a b", "a:\n  b\nc\n", "x(\n  1,\n  2\n)",
        " /- b", "/- a:\n  b=1\n", "a\n  b\n    c\n", "#fff", "// comment\nx",
        "a;\nb", "  x:\n    y:\n      z", "\"a\"   \"b\"", "foo.µ(x)"] {
        let (raw,rows) = parser::interval_capture(src);
        put(&mut out,raw.len());
        for word in raw { put(&mut out, word as usize); }
        total += rows.len();
        put(&mut out,rows.len());
        for row in rows {
            if row[4]!=u32::MAX { emitted+=1; }
            for n in row { put(&mut out, n as usize); }
        }
    }
    println!("{total} interval vectors, {emitted} emitted");
    std::fs::write("intervals.bin",out).unwrap();
}
