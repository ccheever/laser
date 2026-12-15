use crate::dt_columns::{lines, slice, Columns};
use crate::{compile, observe, oracle::Oracle, rng::Rng, script};
use serde_json::json;

fn position(input: &str, value: Option<&str>) -> u64 {
    value.map_or(u64::MAX, |s| {
        ((s.as_ptr() as u64 - input.as_ptr() as u64) << 32) | s.len() as u64
    })
}

fn location(step: &[String], value: Option<&str>) -> u64 {
    let Some(s) = value else { return u64::MAX };
    let mut start = 0;
    for line in step {
        let pos = (s.as_ptr() as usize).wrapping_sub(line.as_ptr() as usize);
        if pos <= line.len() {
            return (((start + pos) as u64) << 32) | s.len() as u64;
        }
        start += line.len();
    }
    panic!("span outside observation");
}

use super::MAX_DEPTH;
thread_local! {
    static ITEMS: std::cell::RefCell<Vec<serde_json::Value>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn item(text: &str, index: usize, open: char, close: char) -> Option<&str> {
    let answer = super::item(text, index, open, close);
    ITEMS.with_borrow_mut(|v| v.push(json!([text, index, open == '{', position(text, answer)])));
    answer
}

pub fn vectors() -> serde_json::Value {
    // state_path::tests plus close delimiters, escaping and early exit.
    item_cases::capture();
    let mut items = ITEMS.take();
    println!("DT_CAPTURE items {}", items.len());
    for text in [
        "[none,true]",
        "[(),false]",
        r#"[some({"[,\"}",[]}),true]"#,
        "[",
        "[\"unterminated,true]",
        "[{],true]",
        "[some(),true]",
        "[some((),()),true]",
        "[{},none]",
        "[true!]",
        "[]",
        "{}",
        "[true,]",
        "[some(nabCdEf0123456789)]",
        "{false,some([true,false])}",
        "[nfffffffffffffffG]",
        "[X0000000000000000]",
        "[n0123456789abcdef]",
        "[\"\\",
        "[\"abc\\]",
        r#"["ñ,🍎",true]"#,
        "[some(false]",
        "[[true,],()]",
        "[none,,]",
        "[false]",
        "some(",
        "{}",
        "{[none],()}",
        "[true,broken]",
    ] {
        let (open, close) = if text.starts_with('{') {
            ('{', '}')
        } else {
            ('[', ']')
        };
        for index in 0..3 {
            let row = json!([
                text,
                index,
                open == '{',
                position(text, super::item(text, index, open, close))
            ]);
            if !items.contains(&row) {
                items.push(row);
            }
        }
    }
    for depth in [63, 64, 65] {
        for (start, end, inner) in [("[", "]", "true"), ("some(", ")", "()"), ("{", "}", "[]")] {
            let text = format!("[{}{inner}{},true]", start.repeat(depth), end.repeat(depth));
            let row = json!([
                text,
                1,
                false,
                position(&text, super::item(&text, 1, '[', ']'))
            ]);
            if !items.contains(&row) {
                items.push(row);
            }
        }
    }
    let source = include_str!("../../corpus/records/observation-paths.contract");
    let script = script::scripted("paths", source, None).unwrap().remove(0);
    let plan = compile(&script.case).unwrap();
    let (obs, _) = observe::run(plan.clone(), Oracle::for_case(&plan, &script.case), &[]);
    let c = Columns::new(&plan);
    let (text, ends) = lines(&obs);
    let mut paths = vec![];
    for path in [
        "gateway.matrix.0.1",
        "gateway.rows.1.absent",
        "remote.state",
        "unknown",
        "unknown.state",
        "gateway.missing",
        "gateway.rows.2.state",
        "gateway.rows.999999999999999999999999999999999999999",
        "gateway.rows.-1",
        "gateway.rows.+0",
        "gateway.rows.01",
        "gateway.rows.length",
        "gateway.matrix.0.9",
        "gateway.phase.state.field",
        "gateway.phase.absent.field",
        "saved.state",
        "gateway.",
        "gateway..phase",
        "",
        ".gateway",
        "gateway",
        "snapshot",
        "held",
        "held.phase.state",
        "gateway.phase.state",
        "gateway.phase.note",
        "gateway.phase.absent",
        "gateway.rows.1.count",
        "gateway.rows.0.count",
        "snapshot.rows.1.state",
        "gateway.rows.0.absent",
        "gateway.phase.count",
        "gateway.rows.4294967295",
        "gateway.rows.4294967294",
        "gateway.rows.00",
        "gateway.rows.0",
        "gateway.rows.1",
        "gateway.rows.2",
        "remote",
        "gateway.matrix.0.0",
        "gateway.matrix.1.0",
    ] {
        paths.push(json!([
            path,
            location(&obs, super::value(&plan, &obs, path))
        ]));
    }
    json!({"items":items, "paths":paths, "types":c.types,"fields":c.fields,"roots":c.roots,
        "names":c.names,"text":text,"ends":ends})
}

pub fn generated() -> usize {
    let mut checked = 0;
    let source="type Pair = {\n  a: number?,\n  b: number[],\n}\ncomponent App:\n  state x = Pair(a=none, b=[1, 2])\n  view:\n    text \"go\"\n";
    let p = contract::compile(source).unwrap();
    let c = Columns::new(&p);
    let mut r = Rng::new(0xbadc0ffee);
    for i in 0..1_000_000 {
        checked += 1;
        let mut s = String::from(*r.pick(&[
            "none",
            "()",
            "false",
            "true",
            "n0000000000000000",
            "nFFFFFFFFFFFFFFFF",
            "[]",
            "{}",
            "\"🍋, \\\"Hi\\\"\"",
            "\0",
            "",
            "nA",
        ]));
        for _ in 0..r.below(5) {
            s = match r.below(5) {
                0 => format!("some({s})"),
                1 => format!("[{s},()]"),
                2 => format!("{{{s}}}"),
                3 => format!("{s}]"),
                _ => format!("\"{s}\""),
            };
        }
        let text = format!("[{s},none,(){}", r.pick(&["]", "]", "", ",]", "}"]));
        let index = r.below(4) as usize;
        let got = crate::dt_ffi::dt_state_item(text.as_bytes(), index as u32, false).unwrap();
        assert_eq!(
            got,
            position(&text, super::item(&text, index, '[', ']')),
            "item {i}: {text:?} {index}"
        );
        let step = vec![format!("slot x {{{s},{text}}}")];
        let path = *r.pick(&[
            "x.a", "x.b", "x.b.0", "x.b.1", "x.b.2", "x.b.03", "x..", "x", "x.a.", "x.a.0",
        ]);
        let (bytes, ends) = lines(&step);
        let got = crate::dt_ffi::dt_state_value(
            &c.types,
            &c.fields,
            &c.roots,
            &c.names,
            &bytes,
            &ends,
            path.as_bytes(),
        )
        .unwrap();
        assert_eq!(
            slice(&step, &ends, got),
            super::value(&p, &step, path),
            "value {i}: {step:?} {path}"
        );
    }
    checked
}
