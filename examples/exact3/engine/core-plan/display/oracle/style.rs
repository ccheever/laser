// Test inputs use the passive label, grid literal and child-box patterns
// from hello. Empty keyword spans stand for a missing direct string.
fn answer(op: u32, a: Vec<u32>, text: &str, value: u32) {
    println!(
        "{}",
        Query {
            a,
            text: text.as_bytes().to_vec()
        }
        .vector(op, value, &[], &[])
    );
}

fn selection(typ: u8, handlers: u32, select: u32, items: &[(u16, &str)], child: bool) {
    let mut p = Plan::default();
    add(&mut p, typ, items);
    p.nodes.to_mut()[0].handlers.len = handlers;
    if child {
        add(&mut p, 1, &[]);
        p.nodes.to_mut()[1].parent = Some(exact_plan::NodesId(0));
    }
    let id = exact_plan::NodesId(0);
    let node = p.node(id);
    let b = p.binding(exact_plan::BindingsId(0));
    let mut a = vec![typ.into(), handlers, select, child as u32];
    let mut text = String::new();
    for &(id, s) in items[..1].iter().chain(items) {
        let start = size(text.len());
        text.push_str(s);
        a.extend([
            (id < 1000) as u32,
            (id % 1000).into(),
            start,
            size(text.len()),
        ]);
    }
    let (selectable, suppress) = match select {
        0 => (
            cp::selectable_text::<0>(&p, id),
            cp::suppress_focus_ring::<0>(&p, &node),
        ),
        67108864 => (
            cp::selectable_text::<67108864>(&p, id),
            cp::suppress_focus_ring::<67108864>(&p, &node),
        ),
        _ => (
            cp::selectable_text::<{ u32::MAX }>(&p, id),
            cp::suppress_focus_ring::<{ u32::MAX }>(&p, &node),
        ),
    };
    for (op, result) in [
        (20, cp::selection_binding(&p, &b) as u32),
        (22, cp::plain_text_style(&p, &node, &b).map_or(2, u32::from)),
        (24, cp::uses_text_selection(&p) as u32),
        (25, selectable as u32),
        (26, cp::selectable_group(&p, id, &b) as u32),
        (27, suppress as u32),
    ] {
        answer(op, a.clone(), &text, result)
    }
}

fn style() {
    for (id, word) in [
        (174, "text"),
        (174, "none"),
        (174, "Text"),
        (203, "none"),
        (203, "solid"),
        (1174, "text"),
        (1203, "none"),
    ] {
        for typ in [0, 1, 5] {
            selection(typ, 0, u32::MAX, &[(id, word)], true)
        }
    }
    for (typ, id, s) in [(0, 174, "text"), (1, 174, "text"), (1, 203, "none")] {
        selection(typ, 0, 0, &[(id, s)], false);
        selection(typ, 1, 67108864, &[(id, s)], false);
        for prop in [10, 13, 14, 112, 113] {
            selection(typ, 0, u32::MAX, &[(id, s), (1000 + prop, "")], true)
        }
    }
    for key in [
        "layout.positioned-paint-order",
        "layout.image-paint-order",
        "node.Canvas",
        "style.z_index",
        "style.opacity",
        "style.translate",
        "style.scale",
        "prop.backgroundMaterial",
        "prop.buttonStyle",
        "layout.positioned-paint-order-unlinked",
        "layout.computed-offset-basis",
        "layout.computed-offset-basis ",
        "",
    ] {
        let used = cp::Counts::from([(String::from(key), 0)]);
        answer(
            35,
            vec![size(key.len())],
            key,
            cp::needs_paint_order(&used) as u32,
        );
        answer(
            36,
            vec![size(key.len())],
            key,
            cp::needs_offset_bases(&used) as u32,
        );
    }
    for id in [
        0, 1, 69, 70, 71, 73, 74, 77, 87, 178, 201, 202, 203, 204, 252, 253, 174, 1070, 1174, 1253,
    ] {
        let mut p = Plan::default();
        add(&mut p, 0, &[(id, "")]);
        let pair = vec![(id < 1000) as u32, (id % 1000).into()];
        answer(32, pair.clone(), "", cp::unread_rows(&p));
        answer(33, pair, "", cp::measures_typography(&p) as u32);
    }
    for (word, count) in [("1fr", Some(1)), ("none", None), ("many", Some(usize::MAX))] {
        let mut p = Plan::default();
        add(&mut p, 0, &[(37, word)]);
        let b = p.binding(exact_plan::BindingsId(0));
        let links = cp::grid_style_links(&p);
        answer(
            41,
            vec![1, 37, 1, 0],
            "",
            links.0 as u32 + 2 * links.1 as u32,
        );
        let offsets: Vec<_> = cp::grid_templates::<true>(&p, &b)
            .map(|(id, _)| id)
            .collect();
        let q = Query {
            a: vec![1, 37, 0, 1, 1, 0, 0, 0, 0, 0],
            text: vec![],
        };
        println!("{}", q.vector(42, size(offsets.len()), &offsets, &[]));
        for s in [word, "different"] {
            let text = format!("{s}{word}");
            answer(
                43,
                vec![size(s.len()), 1, size(text.len())],
                &text,
                cp::grid_template_id::<true>(&p, &b, s).unwrap_or(u32::MAX),
            );
        }
        let value = cp::grid_column_count::<true>(&p, &b, |s| match s {
            "1fr" => Some(1),
            "many" => Some(usize::MAX),
            _ => None,
        });
        let val = count.unwrap_or(0) as u64;
        let q = Query {
            a: vec![count.is_some() as u32, val as u32, (val >> 32) as u32],
            text: vec![],
        };
        let reply = value
            .map(|x| vec![x as u32, ((x as u64) >> 32) as u32])
            .unwrap_or_default();
        println!("{}", q.vector(44, size(reply.len()), &reply, &[]));
    }
    for depth in [0u32, 1, 255, 256, 257] {
        use exact_plan::*;
        let mut p = Plan::default();
        let mut a = vec![0, 0, depth + 1, 0, 0, 0, 0, 0];
        for i in 0..=depth {
            let parent = i.checked_sub(1);
            p.arms.push(ArmsRow {
                region: RegionsId(i),
            });
            p.regions.push(RegionsRow {
                kind: RegionKind::When,
                parent: None,
                arm: parent.map(ArmsId),
                order: 0,
                subject: Default::default(),
                key: Default::default(),
                arms: ArmsRange { start: i, len: 1 },
            });
            a.extend([parent.unwrap_or(u32::MAX), 0, i, 0, 0]);
        }
        a.extend([depth, 0, 0]);
        answer(
            12,
            a.clone(),
            "",
            cp::grid_guard_in_scope::<false>(&p, Some(ArmsId(depth)), ArmsId(0)) as u32,
        );
        a[0] = 1;
        answer(
            12,
            a,
            "",
            cp::grid_guard_in_scope::<true>(&p, Some(ArmsId(depth)), ArmsId(0)) as u32,
        );
    }
}
