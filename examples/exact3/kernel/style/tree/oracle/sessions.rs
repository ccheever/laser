// Use the public API only. Run this exact source once against each
// library and compare the complete streams, including all mask bits.
include!("tree_reference.inc");
use std::io::{BufWriter, Write};
use style::metrics::{self, Column};

fn prop(id: u32, prop: PropId, v: impl Into<PropValue>) -> StyleOp {
    StyleOp::SetProp {
        id,
        prop,
        value: v.into(),
    }
}
fn patch(id: u32, seed: &mut u64) -> StyleOp {
    let mut s = StyleProps::default();
    for field in [
        StyleId::FontSize,
        StyleId::TextColor,
        StyleId::TextAlign,
        StyleId::LineHeight,
        StyleId::ColorScheme,
        StyleId::FontWeight,
        StyleId::BackgroundColor,
        StyleId::TextTransform,
        StyleId::BorderWidthBottom,
    ] {
        let n = next(seed);
        if n & 7 == 0 {
            s.mask.set(field)
        }
        if n & 15 == 3 {
            s.written.set(field)
        }
    }
    if next(seed) & 1 == 0 {
        let n = next(seed) % 9;
        s.mask.set(StyleId::FontSize);
        if n < 4 {
            let i = (next(seed) as usize % TEXT_STYLES.len()) as u8;
            s.relative.put(
                StyleId::FontSize,
                Some((style::relative::Unit::TextStyle(i), 1.0)),
            );
        } else {
            let css = ["1.25em", "0.75rem", "2em", "0.5rem", "1rem"];
            s.set_dynamic(
                StyleId::FontSize,
                &StyleValue::Text(css[(n - 4) as usize].into()),
            )
            .unwrap();
        }
    }
    s.set_dynamic(StyleId::PaddingLeft, &StyleValue::Text("1.5em".into()))
        .unwrap();
    if next(seed) & 3 == 0 {
        s.set_dynamic(StyleId::TextColor, &StyleValue::Text("#6080a050".into()))
            .unwrap();
    }
    if next(seed) & 3 == 0 {
        s.color_scheme = ColorScheme::ALL[(next(seed) % 3) as usize];
        s.mask.set(StyleId::ColorScheme);
    }
    if next(seed) & 1 == 0 {
        s.appearance = Appearance::None;
        s.mask.set(StyleId::Appearance);
    }
    StyleOp::SetStyle {
        id,
        patch: Box::new(s),
    }
}
fn main() {
    let mut out = BufWriter::new(std::io::stdout().lock());
    let mut seed = 0xe711_b840_5136_f3b9;
    let mut count = 0;
    let columns = [
        Column::Web,
        Column::Ios,
        Column::Mac,
        Column::Neutral,
        Column::Material,
        Column::Terminal,
    ];
    let roles = [
        "tab",
        "tablist",
        "radiogroup",
        "menuitem",
        "menuitemradio",
        "menuitemcheckbox",
        "",
        "radio",
        "Tab",
    ];
    for serial in 0..4352 {
        let col = columns[serial % columns.len()];
        metrics::set_column(col);
        let mut t = StyleTree::new();
        let mut ops = vec![];
        for id in 0..5 {
            let kind = [0, 1, 5, 8, 8][next(&mut seed) as usize % 5];
            let role = roles[next(&mut seed) as usize % roles.len()];
            ops.push(operation(0, id, kind, &[]));
            ops.push(prop(id, PropId::AccessibilityRole, role));
            ops.push(prop(
                id,
                PropId::Type,
                ["radio", "button", "select", ""][next(&mut seed) as usize % 4],
            ));
            ops.push(prop(id, PropId::FontShorthand, next(&mut seed) & 1 == 1));
            ops.push(prop(
                id,
                PropId::TestId,
                ["node", ""][next(&mut seed) as usize % 2],
            ));
            if next(&mut seed) & 1 == 1 {
                ops.push(prop(id, PropId::AccessibilityControls, "a"))
            }
            if next(&mut seed) & 1 == 1 {
                ops.push(prop(id, PropId::NavigationKey, "key"))
            }
            if next(&mut seed) & 1 == 1 {
                ops.push(prop(id, PropId::SemanticTag, "header"))
            }
            ops.push(patch(id, &mut seed));
        }
        ops.extend([
            operation(3, 0, 0, &[1]),
            operation(3, 1, 0, &[2]),
            operation(3, 2, 0, &[3, 4]),
            operation(4, 0, 0, &[]),
        ]);
        t.apply(&ops).unwrap();
        t.set_root_font_size([16., 17., 18., 22., 31.][serial % 5])
            .unwrap();
        let old = t.clone();
        t.set_root_font_size([12., 19., 25., 16.][serial % 4])
            .unwrap();
        if serial % 11 == 0 {
            t.apply(&[operation(3, 1, 0, &[2, 3, 9])]).unwrap()
        }
        let id = (next(&mut seed) % 5) as u32;
        let n = t.node(id).unwrap();
        let own = n.computed_style(StyleMask::ALL);
        writeln!(
            out,
            "tree {serial} {id} {:?} {:?} {:?} {:?} {:?} {:?}",
            t.find_by_test_id("node"),
            n.children(),
            n.color_scheme_dark(),
            old.node(id).unwrap().computed(StyleId::FontSize),
            own.mask.words,
            own.written.words
        )
        .unwrap();
        for field in StyleMask::ALL.iter() {
            let value = n.computed(field);
            let snapshot = own.get(field);
            let source = n.source_of(field);
            let starts = n.starts(field);
            let says = n.says(field);
            let borrowed = n.computed_row(field, |s| s.mask.has(field));
            writeln!(
                out,
                "{} {source:?} {} {value:?} {snapshot:?}",
                field.bit(),
                u8::from(starts) + 2 * u8::from(says) + 4 * u8::from(borrowed)
            )
            .unwrap();
            count += 1;
        }
    }
    assert!(count >= 1_000_000);
    writeln!(out, "end {count} {seed:016x}").unwrap();
}
