use exact_sdui_server::diagnostics::*;
fn diag() {
    let agents = include_str!(concat!(
        env!("LANE_ROOT"),
        "/rust/sdui/server/tests/agent_eval.rs"
    ));
    let mut pairs = vec![
        ("slidr", "slider"),
        ("crad", "card"),
        ("USDx", "USD"),
        ("", ""),
        ("é", ""),
        ("🦀x", "x🦀"),
        ("áx", "ax"),
        ("aba", "bab"),
        ("foo", "f"),
        ("abcd", "dbca"),
        ("bad", "ba"),
        ("éX", "éy"),
        ("a", "aa"),
    ];
    for &(a, _) in &pairs[..3] {
        assert!(agents.contains(a));
    }
    for (i, (a, b)) in pairs.drain(..).enumerate() {
        test(
            "edit",
            i,
            format!(
                "ss_is_within_one_edit(a: {},b: {})=={}",
                lit(a),
                lit(b),
                is_within_one_edit(a, b)
            ),
        );
    }
    for (i, op) in CANONICAL_OPS.iter().chain(["zzz"].iter()).enumerate() {
        let mut out = allowed_fields_for_op(op).join("|");
        if !out.is_empty() {
            out.push('|')
        }
        test(
            "fields",
            i,
            format!(
                "ss_check_text(tag: 0,a: {},b: b\"\",want: {})",
                lit(op),
                lit(&out)
            ),
        );
    }
    for (i, key) in [
        "onClick", "onclick", "click", "onTap", "type", "tag", "format", "visible", "if", "show",
        "title", "value", "knd", "teXt", "XXXX", "LABE", "onPreSs",
    ]
    .iter()
    .enumerate()
    {
        let field = suggest_field("node", key);
        test(
            "field",
            i,
            format!(
                "ss_check_text(tag: 1,a: b\"node\",b: {},want: {})",
                lit(key),
                lit(field.as_deref().unwrap_or(""))
            ),
        );
    }
    for (i, key) in ["slidr", "SLIDER", "slider", "mismatch", "SILDER", "SLIDEr"]
        .iter()
        .enumerate()
    {
        let set = ["slider", "SLIDEr", "slidr"];
        let ans = suggest_closest(key, set);
        let span = ans.map_or(u64::MAX, |s| {
            ((s.len() as u64) << 32) | set.concat().find(&s).unwrap() as u64
        });
        test(
            "closest",
            i,
            format!("ss_check_closest(key: {},want: {span})", lit(key)),
        );
    }
    test(
        "schema",
        0,
        format!(
            "ss_check_text(tag: 2,a: b\"\",b: b\"\",want: {})",
            lit(&widget_schema_card())
        ),
    );
    let fix = format_did_you_mean(Some("onPress".into())).unwrap();
    test(
        "fix",
        0,
        format!(
            "ss_check_text(tag: 3,a: b\"onPress\",b: b\"\",want: {})",
            lit(&fix)
        ),
    );
}
