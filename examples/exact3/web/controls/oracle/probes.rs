fn main() {
    let row_mask = |h: &Hooks, arg: bool| {
        [
            h.single_line(),
            h.input_text(),
            h.retires(),
            h.drops_controls(),
            h.all_read(),
            h.disabled,
            h.inert,
            h.many,
            h.activates_early(),
            h.event_dispatch() == Some(true),
            h.selected,
            h.retired_events,
            h.selected && h.text_rows && arg && !h.routed,
            h.retires(),
        ]
        .into_iter()
        .rev()
        .fold(0u32, |m, f| m << 1 | u32::from(f))
    };
    if !AUDIT {
        // A text-only reader without restoration and an editable-only editor.
        for bits in [1 | (1 << 9) | (1 << 26), 1 | (1 << 23)] {
            let h = state(bits);
            let activation = h.ordinary_activation().unwrap();
            println!("[0,{},0,5,0,{activation:?}]", h.control_mask());
        }
        // Start with one single-line input, then change one selector at a time.
        let text = (1u64 << 9) | (1 << 10);
        for change in [0, 1 << 9, 1 << 10, 1 << 11, 1 << 19, 1 << 23, 1 << 25, 1 << 29] {
            let h = state(text ^ change);
            let mask = row_mask(&h, false);
            println!("[50,{},0,0,0,\"{mask}\"]", h.control_mask());
        }
    }
    for (i, r) in RULES.iter().enumerate() {
        for absent in [None, Some(WRITER_ABSENT)] {
            let decision = decide(r, absent);
            let rule = i + 17 * usize::from(absent.is_some());
            for (f, value) in [
                decision.class,
                decision.awaited.unwrap_or(""),
                decision.clause.unwrap_or(""),
            ]
            .iter()
            .enumerate()
            {
                println!("[30,{rule},0,0,{f},{value:?}]");
            }
            let note = notes([("index.html", &decision, None)].into_iter());
            println!("[31,{rule},0,0,0,{note:?}]");
        }
    }
    let mut bits = 1172u64;
    for i in 0..40 {
        bits = bits.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut h = state(bits);
        h.selected = true;
        h.text_node = (i % 3 == 0).then_some(if i == 0 { u32::MAX } else { i });
        let arg = i % 2 == 1;
        let mut emit = |op: u32, h: &Hooks, s: &str| {
            println!(
                "[{op},{},{},{},{},{s:?}]",
                h.control_mask(),
                h.text_node.unwrap_or(0),
                h.control_reader(),
                arg as u8
            );
        };
        if i < 12 {
            emit(0, &h, &h.ordinary_activation().unwrap());
            emit(1, &h, &h.ordinary_bootstrap(arg).unwrap());
            let rows = h.ordinary_rows("", arg);
            emit(11, &h, &rows.record);
            emit(14, &h, &rows.listeners);
            emit(17, &h, &rows.retire);
        }
        if !AUDIT {
            for (j, s) in [
                h.closed().unwrap_or("").to_owned(),
                h.blocked(),
                h.door(arg),
                h.present_repair(arg, pick(h.change, "&&!(n._offer&&!run)")),
            ]
            .into_iter()
            .enumerate()
            {
                emit(40 + j as u32, &h, &s);
            }
            for (j, s) in h.return_order().iter().enumerate() {
                emit(44 + j as u32, &h, s);
            }
            emit(50, &h, &row_mask(&h, arg).to_string());
            let prev = h.clone();
            h.fresh_only(
                arg,
                ColdControls {
                    mounted: i & 2 != 0,
                    mounted_reader: i & 4 != 0,
                },
            );
            emit(51, &prev, &format!("{}{}", i & 6, h.fresh_only as u8));
        }
        if i < 12 {
            h.ordinary = false;
            h.text_rows = true;
            h.other_rows = false;
            h.managed_textarea = false;
            h.text = true;
            h.change = false;
            h.editable = false;
            h.fresh_only = i % 4 == 1;
            h.gesture_keys = if i % 2 == 0 {
                "'n1'".into()
            } else {
                String::new()
            };
            h.reader = Some(match i % 5 {
                0 => text::Reader::Single,
                1 => text::Reader::Multi(2),
                2 => text::Reader::Either(1),
                3 => text::Reader::Absent,
                _ => text::Reader::Mixed,
            });
            emit(2, &h, &h.text_activation(arg).unwrap());
            if i == 0 {
                let mut single = h.clone();
                single.fresh_only = false;
                single.presses = true;
                single.unread = true;
                for closed in 0..4 {
                    single.disabled = closed & 1 != 0;
                    single.inert = closed & 2 != 0;
                    emit(2, &single, &single.text_activation(arg).unwrap());
                }
            }
            emit(3, &h, &h.text_history());
            let mut row = RowHooks {
                control_dispatch: h.event_dispatch(),
                ..RowHooks::default()
            };
            if h.textarea {
                row.attrs.push_str("if(name==='value'&&row.tag==='textarea'){if(fresh)node.defaultValue=value;continue;}");
            }
            h.text_rows(&mut row);
            emit(25, &h, row.press);
            for (j, s) in [
                &row.attrs,
                &row.record,
                &row.binding,
                &row.rebind.unwrap_or_default(),
                &row.listeners,
            ]
            .iter()
            .enumerate()
            {
                emit(20 + j as u32, &h, s);
            }
        }
    }
}
