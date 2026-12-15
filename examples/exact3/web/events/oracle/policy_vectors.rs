fn policies(rows: &mut Vec<serde_json::Value>) {
    use serde_json::json;
    let compiled = contract::compile("component App\n  view\n    text \"Hello\"\n").unwrap();
    for flags in 0u32..16 {
        let manifest = json!({"web_tooltips":{"dismiss_on_keydown":flags&1!=0,
            "placement":if flags&2!=0{"below"}else{"above"},"viewport_inset":flags,
            "show_shortcuts":flags&4!=0,"focus_delay_ms":null,"hover_delay_ms":65535,
            "pointer_center_max_width":flags,"follow_on_resize":flags&8!=0}});
        let plan = crate::plan::Plan::new(&compiled);
        let mut page = crate::projection::Page::default();
        crate::tooltip::Policy::from_manifest(&manifest)
            .unwrap()
            .publish(&plan, &mut page);
        rows.push(json!([
            "tooltip",
            [0, flags, flags, 180, 65535, flags],
            page.html
        ]));
        let rules = plan.facts.part_rules.borrow();
        for part in [1, 2] {
            let rule = rules
                .iter()
                .find(|s| s.contains("::after") == (part == 2))
                .cloned()
                .unwrap_or_default();
            rows.push(json!([
                "tooltip",
                [part, flags, flags, 180, 65535, flags],
                rule
            ]));
        }
    }
    for lists in [
        [vec![], vec![], vec![]],
        [vec!["Ctrl+K", "<\u{2028}"], vec!["-->", "a\"\n"], vec!["⌘"]],
    ] {
        let mut page = crate::projection::Page::default();
        let policy: crate::shortcuts::Policy = serde_json::from_value(
            json!({"in_editors":lists[0],"repeat":lists[1],"when_hidden":lists[2]}),
        )
        .unwrap();
        crate::shortcuts::publish(&policy, &mut page);
        let mut data = String::new();
        let mut ends = Vec::new();
        for s in lists.iter().flatten() {
            data.push_str(s);
            ends.push(data.len());
        }
        rows.push(json!(["shortcuts",[data,{"words":ends},lists[0].len(),lists[0].len()+lists[1].len()],page.html]));
    }
}
