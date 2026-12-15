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
        let state = [
            flags & 1,
            (flags >> 1) & 1,
            flags,
            (flags >> 2) & 1,
            180,
            65535,
            flags,
            (flags >> 3) & 1,
        ];
        rows.push(json!(["tooltip_part",[0,{"words":state}],page.html]));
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
        let (values, table) =
            value_table(&json!({"in_editors":lists[0],"repeat":lists[1],"when_hidden":lists[2]}));
        let values = String::from_utf8(values).unwrap();
        let mut state = [0; 8];
        let mut i = 5;
        while i < table.len() {
            let key = &values[table[i + 2] as usize..table[i + 3] as usize];
            let slot = ["in_editors", "repeat", "when_hidden"]
                .iter()
                .position(|k| *k == key)
                .unwrap();
            state[slot] = i;
            i = table[i + 1] as usize;
        }
        rows.push(json!(["chords",[values,{"words":table},{"words":state}],page.html]));
        let mut data = String::new();
        let mut ends = Vec::new();
        for s in lists.iter().flatten() {
            data.push_str(s);
            ends.push(data.len());
        }
        rows.push(json!(["shortcuts",[data,{"words":ends},lists[0].len(),lists[0].len()+lists[1].len()],page.html]));
    }
}

fn policy_failures(rows: &mut Vec<serde_json::Value>) {
    use serde_json::json;
    let p = contract::compile("component App\n  view\n    text \"x\"\n").unwrap();
    let plan = crate::plan::Plan::new(&p);
    for v in [
        json!({}),
        json!([]),
        json!(true),
        json!(null),
        json!(1.0),
        json!(1.25),
        json!(-0.0),
        json!(1e300),
        json!(i64::MIN),
        json!(u64::MAX),
        json!(f64::from_bits(1)),
        json!(f64::MAX),
        json!({"repeat":[1.0]}),
        json!({"hover_delay_ms":1.5e-7}),
        json!({"viewport_inset":-0.0}),
        json!({"viewport_inset":1e300}),
        json!({"viewport_inset":i64::MIN}),
        json!({"placement":{"below":1.25}}),
        json!(-1),
        json!("☃\n"),
        json!({"unknown":[]}),
        json!({"placement":"left"}),
        json!({"placement":null}),
        json!({"placement":{"above":true}}),
        json!({"placement":{}}),
        json!({"placement":{"below":null}}),
        json!({"placement":{"above":null,"below":null}}),
        json!({"placement":{"what":null}}),
        json!({"placement":[null]}),
        json!({"in_editors":false}),
        json!({"in_editors":[null]}),
        json!({"repeat":[1]}),
        json!({"repeat":[[""]]}),
        json!({"when_hidden":[{}]}),
        json!({"when_hidden":[true]}),
        json!({"dismiss_on_keydown":1}),
        json!({"follow_on_resize":"yes"}),
        json!({"focus_delay_ms":null}),
        json!({"hover_delay_ms":65536}),
        json!({"viewport_inset":-1}),
        json!({"viewport_inset":65535}),
        json!({"viewport_inset":18446744073709551615u64}),
        json!({"viewport_inset":0.1}),
        json!([true, "below", 1, false, null, null, 0, true, 1, 2]),
        json!([[], [], [], 1, 2]),
        json!({"in_editors":["abc"],"repeat":["","🦀"]}),
        json!({"placement":"below","show_shortcuts":true}),
    ] {
        let (data, table) = value_table(&v);
        for which in [0u32, 1] {
            let reason = if which == 1 {
                crate::tooltip::Policy::from_manifest(&json!({"web_tooltips":v}))
                    .err()
                    .map(|e| e.message)
            } else {
                crate::shortcuts::read(&json!({"web_shortcuts":v}), &plan).err()
            };
            rows.push(json!(["policy",[which,data,{"words":table}],reason.unwrap_or_default()]));
        }
    }
}
