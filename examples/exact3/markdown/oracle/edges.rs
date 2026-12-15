// Additional oracle inputs around refusal and acceptance thresholds.
use exact_markdown::*;
include!("capture.rs");
include!("small.rs");

mod refusals;
include!("audit_cases.rs");
include!("generated.rs");
include!("boundaries.rs");
#[test]
fn edges() {
    audit_cases();
    second_audit();
    compose(48);
    boundaries();
    let a = refusals::edited_records();
    let k = r#"[{"name":"","scheme":"UP:","role":"button"},{"name":"empty","prefix":"","role":"link"}]"#;
    let f = r#"[{"source":"","ariaLabel":"accessible","direction":"custom"}]"#;
    CFG.with(|v| {
        v.borrow_mut().push((a.clone(), (k.into(), f.into(), 2)));
        v.borrow_mut().push((a.spoken(), (k.into(), f.into(), 3)));
    });
    log_config(&a);
    log_config(&a.spoken());
    style_with("[x](up:1)", None, &a);
    log_case(
        38,
        "",
        Range::default(),
        "",
        &a,
        &u32::from(a.face("").is_some()).to_string(),
    );
    for prefix in [
        r#"\u0000"#,
        r#"\u007f"#,
        r#"\u0080"#,
        r#"\u07ff"#,
        r#"\u0800"#,
        r#"\ud7ff"#,
        r#"\ud800"#,
        r#"\ud800\udc00"#,
        r#"\udbff\udfff"#,
        r#"\udc00"#,
        r#"\udfff"#,
        r#"\ue000"#,
        r#"\ud800\u0001"#,
        r#"\uD800\uE000"#,
        r#"\ud800x0000"#,
        r#"\u0xy0"#,
        r#"\u1"#,
        r#"\b\f\n\r\t\/\"\\"#,
        r#"\q"#,
        "",
        "🎨",
    ] {
        let k = format!(r#"[{{"name":"a","prefix":"{prefix}"}}]"#);
        parse(&k, "[]");
    }
    for tail in [
        "",
        "]x",
        ",]",
        ",#]",
        ",[]]",
        ",{}]",
        ",false]",
        r#",{"k":}]"#,
        r#",{"k" 1}]"#,
        r#",{"k":"v",}]"#,
        r#",{"k":"x" "k":1}]"#,
        r#",{"k":"v}]"#,
        ",\"\\",
        ",\"\\u",
        ",null,]",
        ",false true]",
        ",1,2,3]",
    ] {
        let input = format!(r#"[{{"name":"x","link":"x:","source":"x"}}{tail}"#);
        parse(&input, &input);
    }
    for n in [14, 15, 16, 17] {
        let s = format!(
            r#"[{{"name":"k","link":"x:"}},{}true{}]"#,
            "[".repeat(n),
            "]".repeat(n)
        );
        parse(&s, "[]");
    }
    for k in [
        r#"[{"name":"x","link":":"}]"#,
        r#"[{"name":"x","link":"A:"}]"#,
        r#"[{"name":"x","link":"A:","prefix":"@"}]"#,
        r#"[{"name":"x","prefix":1,"prefix":"x"}]"#,
        r#"[{"name":"x","link":"relative","role":"link"}]"#,
    ] {
        parse(
            k,
            r#"[{"source":"x","direction":"auto"},{"source":"x","label":"new","direction":"rtl"}]"#,
        );
    }
    for arg in [
        "0", "1", "6", "7", "255", "256", "000001", "-1", "+", "+6", "6 ", "❄",
    ] {
        wire::edit("x", Range::caret(0), "heading", arg);
    }
    for name in [
        "bold",
        "italic",
        "strike",
        "code",
        "link",
        "heading",
        "task",
        "ordered",
        "bullet",
        "quote",
        "toggleTask",
        "footnote",
        "figure",
        "indent",
        "outdent",
        "codeblock",
        "newline",
        "unknown",
    ] {
        wire::edit("~~~\nx\n~~~", Range::caret(4), name, "1");
    }
    for n in [31, 32, 33] {
        for s in [
            format!("{}x{}", "[".repeat(n), "](u)".repeat(n)),
            format!("[a]({}x{})", "(".repeat(n), ")".repeat(n)),
        ] {
            style(&s, None);
            plain(&s);
        }
    }
    for n in [2047, 2048, 2049] {
        reply_runs(&"a".repeat(n));
    }
    for n in [15, 16, 17] {
        reply_runs(&"**a** . ".repeat(n));
    }
}
