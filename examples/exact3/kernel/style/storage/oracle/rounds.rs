// Built against the untouched style crate. No forwarding module participates.
use exact_kernel_style::{
    style::relative::Unit, Dimension, Direction, InheritedStyle, LineHeight, RowValue, StyleId,
    StyleMask, StyleProps,
};
use laser_style as k;

include!("resolve.inc");

fn compare_loan(i: usize, x: u32, y: u32) {
    // All rounds enter the equality continuation. Include matching NaN payloads,
    // opposite signed zeros and equal magnitudes of different kinds.
    let a = f32::from_bits(x);
    let b = match (i / 5) % 4 {
        0 => a,
        1 => -a,
        2 => 0.,
        _ => f32::from_bits(y),
    };
    let (id, old, new) = match i % 5 {
        0 => (
            StyleId::FontSize,
            RowValue::Number(a.into()),
            RowValue::Number(b.into()),
        ),
        1 => (
            StyleId::LineHeight,
            RowValue::LineHeight(LineHeight::Length(a)),
            RowValue::LineHeight(LineHeight::Length(b)),
        ),
        2 => (
            StyleId::Width,
            RowValue::Dimension(Dimension::Points(a)),
            RowValue::Dimension(Dimension::Points(b)),
        ),
        3 => (
            StyleId::LineHeight,
            RowValue::LineHeight(LineHeight::Number(a)),
            RowValue::LineHeight(LineHeight::Length(b)),
        ),
        _ => (
            StyleId::Width,
            RowValue::Dimension(Dimension::Percent(a)),
            RowValue::Dimension(Dimension::Points(b)),
        ),
    };
    let mut selected = StyleMask::ALL;
    let action = k::ks_storage_resolve(
        id.bit(),
        &StyleMask::ALL.words,
        storage_resolved_value(id, &old),
        storage_resolved_value(id, &new),
        &mut selected.words,
    )
    .unwrap();
    let equal = old == new;
    assert_eq!(
        action,
        if equal { 0 } else { 2 },
        "row {id:?} {i} {x:08x} {y:08x}"
    );
    assert_eq!(
        selected,
        if equal {
            StyleMask::ALL
        } else {
            StyleMask::of(id)
        }
    );
}

fn next(seed: &mut u32) -> u32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    *seed
}

fn main() {
    let count = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let mut seed = 0x5ca1_0031;
    let edges = [
        0, 0x80000000, 1, 0x80000001, 0x7f800000, 0xff800000, 0x7fc01234, 0xff800001, 0x7f7fffff,
    ];
    let mut raw = [0u64; 256];
    let mut pool = [k::KsRowValue::default(); 256];
    let mut blocks = [k::KsRows::default(); 4];
    let mut words = [0; 520];
    let mut saved = [k::KsRowValue::default(); 63];
    let mut old = saved;
    let mut before = StyleProps::default();
    let mut source = StyleProps::default();
    let mut selection = StyleMask::EMPTY;
    let schema: serde_json::Value =
        serde_json::from_str(include_str!("../../../kernel/tables/schema.json")).unwrap();
    let mut groups: [Vec<u32>; 4] = Default::default();
    for row in schema["styles"].as_array().unwrap() {
        let group = if row["cold"] == true {
            1
        } else if row["rare"] == true {
            2
        } else if row["separate"] == true {
            3
        } else {
            0
        };
        groups[group].push(u32::try_from(row["bit"].as_u64().unwrap()).unwrap());
    }
    let mut spans = [k::KsRows {
        first: 0,
        count: 2,
        refs: 1,
    }; 63];
    spans[7].first = 2;
    spans[7].count = 4;
    for i in 0..count {
        let x = edges.get(i).copied().unwrap_or_else(|| next(&mut seed));
        let y = edges.get(i).copied().unwrap_or_else(|| next(&mut seed));
        compare_loan(i, x, y);
        let weight = next(&mut seed) as u16;
        let dir = (next(&mut seed) & 1) as u8;
        let mut flags = [0u64; 8];
        for word in &mut flags {
            *word = u64::from(next(&mut seed)) | u64::from(next(&mut seed)) << 32;
        }
        selection.words.copy_from_slice(&flags[..4]);
        let mut make = |style: &mut StyleProps,
                        n: u32,
                        w: u16,
                        d: u8,
                        out: &mut [k::KsRowValue]| {
            style.font_size = f32::from_bits(n);
            style.font_weight = w;
            style.direction = Direction::from_wire(d).unwrap();
            style.translate.x = f32::from_bits(x);
            style.translate.y = f32::from_bits(y);
            raw[60] = u64::from(x) | (u64::from(y) << 32);
            raw[64] = n.into();
            raw[65] = w.into();
            raw[42] = u64::from(d) | (1 << 32);
            let handle = k::ks_storage_capture(&raw, &mut blocks, &mut pool).unwrap();
            if i == 0 {
                for (j, block) in blocks.iter().enumerate() {
                    let actual = &pool[block.first as usize..(block.first + block.count) as usize];
                    assert_eq!(
                        groups[j],
                        actual.iter().map(|r| r.payload).collect::<Vec<_>>()
                    );
                }
            }
            let table = k::ks_storage_project(&handle, &blocks, &pool, &flags, &mut words).unwrap();
            assert_eq!(words[..8], flags);
            let RowValue::Vec2(vector) = style.get(StyleId::Translate) else {
                panic!()
            };
            assert_eq!(words[9 + 2 * 60] as u32, vector.x.to_bits());
            assert_eq!((words[9 + 2 * 60] >> 32) as u32, vector.y.to_bits());
            let view = k::ks_storage_inherit(table, &words, &StyleMask::ALL.words, out).unwrap();
            if let RowValue::Number(v) = style.get(StyleId::FontSize) {
                if v.is_nan() {
                    assert!(f64::from_bits(out[2].bits).is_nan(), "widening {n:08x}");
                } else {
                    assert_eq!(out[2].bits, v.to_bits(), "widening {n:08x}");
                }
            } else {
                panic!()
            }
            assert_eq!(out[3].bits, (w as f64).to_bits());
            assert_eq!(out[0].bits, d as u64);
            (table, view)
        };
        let (_, view) = make(&mut before, x, weight, dir, &mut old);
        let (table, _) = make(&mut source, y, !weight, dir ^ 1, &mut saved);
        saved.copy_from_slice(&old);
        assert_eq!(
            k::ks_storage_inherit(table, &words, &selection.words, &mut saved)
                .unwrap()
                .count,
            63
        );
        before.line_height = LineHeight::Length(f32::from_bits(x));
        source.line_height = LineHeight::Length(f32::from_bits(y));
        let original = InheritedStyle::new(&before);
        let mut copy = InheritedStyle::new(&before);
        copy.copy_rows(&source, selection);
        let expected = copy.changed_mask(&original);
        let rhs = if selection.has(StyleId::LineHeight) {
            y
        } else {
            x
        };
        let diff = k::ks_storage_typed(
            view,
            view,
            &old,
            &saved,
            &spans,
            &spans,
            &[0, 0, 0, 2, 1, x.into()],
            &[0, 0, 0, 2, 1, rhs.into()],
        )
        .unwrap();
        let mut got = [0; 4];
        assert!(k::ks_inherited_style_changed_mask(diff, &mut got).unwrap());
        assert_eq!(expected.words, got, "inherited {i}");

        let mut a = exact_kernel_style::style::relative::Relative::default();
        let mut b = exact_kernel_style::style::relative::Relative::default();
        a.put(StyleId::Width, Some((Unit::Em, f32::from_bits(x))));
        a.put(StyleId::Height, Some((Unit::Em, f32::from_bits(y))));
        b.put(StyleId::Height, Some((Unit::Rem, f32::from_bits(x))));
        b.put(StyleId::FontSize, Some((Unit::Rem, f32::from_bits(y))));
        let entry = |row, unit, value_bits| k::KsRelativeEntry {
            row,
            unit,
            argument: 0,
            valueBits: value_bits,
        };
        let left = [entry(0, 1, x), entry(1, 1, y)];
        let right = [entry(1, 0, x), entry(64, 0, y)];
        let mut dst = [k::KsRelativeEntry::default(); 3];
        let result = k::ks_storage_relative(&left, &right, &selection.words, &mut dst).unwrap();
        a.copy(&b, selection);
        assert_eq!(result.first, 0);
        assert_eq!(result.count as usize, a.iter().count());
        for (r, (id, u, n)) in dst.iter().zip(a.iter()) {
            assert_eq!(
                (r.row, r.unit, r.valueBits),
                (id.bit(), u32::from(matches!(u, Unit::Em)), n.to_bits())
            );
        }
    }
    println!("{count}");
}
