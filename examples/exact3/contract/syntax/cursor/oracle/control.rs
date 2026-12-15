use cs_capture::parser;

fn put(dst: &mut Vec<u8>, n: usize) {
    dst.extend(u32::try_from(n).unwrap().to_le_bytes());
}
fn block(s: &str, required: bool, dst: &mut Vec<u8>) {
    let (status, pos, seq, items, events) = parser::block_capture(s, required);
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
