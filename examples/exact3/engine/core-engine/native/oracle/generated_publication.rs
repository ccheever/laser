// Run in the tab fixture's reader epoch, with real node IDs, layout and
// route entries. Both publishers see the same reader, tables and edits.
#[cfg(test)]
fn generated_publication(
    plan: &exact_plan::Plan,
    reader: &ReaderProjection,
    numbers: &NodeNumbers,
    tables: &mut Tables,
) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static RAN: AtomicBool = AtomicBool::new(false);
    if tables.sides.tab_bars.is_empty() || RAN.swap(true, Ordering::Relaxed) {
        return;
    }
    let (root, a, b) = tables
        .items
        .iter()
        .find_map(|item| {
            let parent = numbers.resolve(reader, item.node.node)?;
            let mut direct = item.children.iter().copied().filter(|&node| {
                numbers
                    .resolve(reader, node)
                    .and_then(|id| reader.get(id))
                    .and_then(|row| row.layout)
                    .and_then(|l| l.parent)
                    == Some(parent)
            });
            Some((item.node.node, direct.next()?, direct.next()?))
        })
        .expect("two visible siblings");
    let saved: Vec<_> = tables
        .sides
        .texts
        .iter()
        .map(|(&id, (_, s))| (id, s.clone()))
        .collect();
    let entries: Vec<_> = tables
        .sides
        .entries
        .iter()
        .map(|(&id, (e, _))| (id, e.outlet))
        .collect();
    let take_tabs = |s: &mut exact_scene::Sides| {
        (
            std::mem::take(&mut s.tab_bars),
            std::mem::take(&mut s.tab_bar_items),
            std::mem::take(&mut s.tab_bar_accessories),
            std::mem::take(&mut s.covered),
        )
    };
    let mut passed = 0;
    let mut positive = 0;
    let mut negative = 0;
    for i in 0..crate::native::ce_generated::CASES {
        let raw = (i as u64 + 1).wrapping_mul(0x9e3779b97f4a7c15);
        let text = match i % 11 {
            0 => String::new(),
            1 => " \t\n".into(),
            _ => format!(" \u{61c} {raw}:海\n\0 "),
        };
        for (_, s) in tables.sides.texts.values_mut() {
            s.clone_from(&text);
        }
        for (e, _) in tables.sides.entries.values_mut() {
            e.outlet = if i % 13 == 0 { 0 } else { raw as u32 };
        }
        let covered = i % 2 == 0;
        tables.sides.covered.clear();
        publish(plan, reader, numbers, tables, covered);
        let expected = take_tabs(&mut tables.sides);
        if expected.0.is_empty() {
            negative += 1;
        } else {
            positive += 1;
        }
        generated_tabs(plan, reader, numbers, tables, !covered);
        assert_eq!(
            take_tabs(&mut tables.sides),
            expected,
            "tabs {i} {text:?} {raw:x}"
        );
        crate::native::ce_generated::navigation_case(i, reader, numbers, [root, a, b], raw, &text);
        passed += 1;
    }
    assert!(positive > 0 && negative > 0);
    eprintln!("native publication {passed} each, tabs {positive} published {negative} omitted");
    for (id, s) in saved {
        tables.sides.texts.get_mut(&id).unwrap().1 = s;
    }
    for (id, outlet) in entries {
        tables.sides.entries.get_mut(&id).unwrap().0.outlet = outlet;
    }
    publish(plan, reader, numbers, tables, true);
}
