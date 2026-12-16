use exact_kernel_style::{
    wire::codec::{Reader, Writer},
    Dimension, InheritedStyle, LineHeight, StyleId, StyleMask, StyleProps,
};

fn emit(key: &str, data: &[u8]) {
    print!("{key} ");
    for byte in data {
        print!("{byte:02x}");
    }
    println!();
}

fn words(bytes: &mut Vec<u8>, mask: StyleMask) {
    for word in mask.words {
        bytes.extend(word.to_le_bytes());
    }
}

fn projection(mask: StyleMask, patch: StyleMask) {
    let a = StyleProps::default();
    let mut b = a.clone();
    b.font_size = 27.5;
    b.line_height = LineHeight::Length(42.);
    b.opacity = 0.125;
    b.stroke_width = 5.;
    b.font_stretch = 125.;
    b.local_inset_top = Dimension::Points(3.);
    let original = InheritedStyle::new(&a);
    let mut current = InheritedStyle::new(&a);
    current.copy_rows(&b, mask);
    let other = InheritedStyle::new(&b);
    let mut data = Vec::new();
    words(&mut data, mask);
    words(&mut data, patch);
    words(&mut data, StyleMask::INHERITED);
    words(&mut data, original.changed_mask(&other));
    words(&mut data, current.changed_mask(&original));
    words(&mut data, current.changed_mask(&other));
    let ids = mask.iter().collect::<Vec<_>>();
    data.extend(u32::try_from(ids.len()).unwrap().to_le_bytes());
    for id in ids {
        data.extend(id.bit().to_le_bytes());
        data.push(patch.has(id) as u8);
    }
    emit("project", &data);
}

fn domain() {
    // Extract the order and guard kinds from the stock schema. Check the
    // resulting errors separately through real validate_domain calls.
    let schema: serde_json::Value =
        serde_json::from_str(include_str!("../../tables/schema.json")).unwrap();
    let mut rules = Vec::new();
    for row in schema["styles"].as_array().unwrap() {
        let id = row["bit"].as_u64().unwrap() as u8;
        let mut add = |code| rules.extend([id, code]);
        match row["codec"].as_str().unwrap() {
            "line-height" => add(1),
            "dimension" => {
                if row["admitsAuto"] != true {
                    add(2);
                }
                if row["refusesPercent"] == true {
                    add(3);
                }
            }
            "tracks" => add(5),
            "placement" => add(6),
            "transitions" => add(7),
            "animations" if row["ends"] == true => add(9),
            "animations" => add(8),
            _ => {}
        }
    }
    emit("rules", &rules);
    for mode in 0..32 {
        let mut s = StyleProps::default();
        s.padding_left = Dimension::Auto;
        s.line_height = LineHeight::Length(-2.);
        s.rare.column_width = Dimension::Percent(0.7);
        s.local_inset_left = Dimension::Auto;
        s.opacity = f32::NAN;
        for (i, id) in [
            StyleId::PaddingLeft,
            StyleId::LineHeight,
            StyleId::ColumnWidth,
            StyleId::LocalInsetLeft,
            StyleId::Opacity,
        ]
        .into_iter()
        .enumerate()
        {
            if mode & (1 << i) != 0 {
                s.mask.set(id);
            }
        }
        let mut data = Vec::new();
        words(&mut data, s.mask);
        data.extend(format!("{:?}", s.validate_domain()).bytes());
        emit("domain", &data);
    }
}

fn wire() {
    for mode in 0..16 {
        let mut a = StyleProps::default();
        a.opacity = 0.25;
        a.font_size = 13.;
        a.width = Dimension::Points(20.);
        let mut b = StyleProps::default();
        b.opacity = 0.75;
        b.font_size = 16.;
        b.width = Dimension::Points(500.);
        for (i, id) in [
            StyleId::Width,
            StyleId::GridAutoFlow,
            StyleId::Opacity,
            StyleId::FontSize,
        ]
        .into_iter()
        .enumerate()
        {
            a.mask.set(id);
            if mode & (1 << i) != 0 {
                b.mask.set(id);
            }
        }
        let mut w = Writer::new();
        a.encode_overlaid(a.mask, b.mask, &b, &mut w);
        let mut data = w.as_slice().to_vec();
        let mut r = Reader::new(&data);
        let decoded = StyleProps::decode_patch(&mut r).unwrap();
        assert!(r.is_empty());
        let mut again = Writer::new();
        decoded.encode_patch(&mut again);
        assert_eq!(again.as_slice(), data.as_slice());
        for len in 0..data.len() {
            let mut short = Reader::new(&w.as_slice()[..len]);
            let error = StyleProps::decode_patch(&mut short).unwrap_err();
            data.extend((short.position() as u32).to_le_bytes());
            data.extend(format!("{error:?}").bytes());
        }
        emit("wire", &data);
    }
}

fn retained() {
    use exact_kernel_style::style::relative::Unit;
    let mut before = StyleProps::default();
    let mut after = before.clone();
    before.relative.put(StyleId::Width, Some((Unit::Rem, 2.0)));
    before.relative.put(StyleId::Height, Some((Unit::Em, 3.0)));
    after
        .relative
        .put(StyleId::Height, Some((Unit::Ramp(2), -0.0)));
    after
        .relative
        .put(StyleId::FontSize, Some((Unit::TextStyle(1), 5.0)));
    after.font_size = 92.;
    after.font_weight = 565;
    after.direction = exact_kernel_style::Direction::Rtl;
    after.text_indent = f32::from_bits(0xffc12345);
    let snap = InheritedStyle::new(&before);
    for mask in [
        StyleMask::EMPTY,
        StyleMask::ALL,
        StyleMask::of(StyleId::Height),
        StyleMask::of(StyleId::Direction),
    ] {
        let mut current = before.clone();
        let mut view = InheritedStyle::new(&current);
        view.copy_rows(&after, mask);
        current.copy_rows(&after, mask);
        let mut result = Vec::new();
        words(&mut result, view.changed_mask(&snap));
        for (id, unit, n) in current.relative.iter() {
            result.extend(format!("{id:?} {unit:?} ").bytes());
            result.extend(n.to_bits().to_le_bytes());
        }
        result.extend(format!("{view:?} {view:#?}").bytes());
        emit("retained", &result);
    }
}

fn resolved_rows() {
    use exact_kernel_style::{style::relative::Unit, RowValue, StyleValue};
    fn pack(out: &mut Vec<u8>, v: RowValue<'_>) {
        let (tag, bits) = match v {
            RowValue::Number(n) => (29, n.to_bits()),
            RowValue::Dimension(Dimension::Points(x)) => {
                (28, (2u64 << 32) + u64::from(x.to_bits()))
            }
            RowValue::LineHeight(LineHeight::Length(x)) => {
                (0, (2u64 << 32) + u64::from(x.to_bits()))
            }
            _ => (37, 0),
        };
        out.push(tag);
        out.extend(bits.to_le_bytes());
    }
    for id in [
        StyleId::Width,
        StyleId::PaddingLeft,
        StyleId::FontSize,
        StyleId::LineHeight,
        StyleId::LetterSpacing,
        StyleId::Opacity,
        StyleId::FontWeight,
        StyleId::Order,
        StyleId::ZIndex,
    ] {
        for initial in [None, Some(16.), Some(-0.)] {
            for px in [
                -1.0f32,
                0.,
                -0.,
                0.1,
                16.,
                21.,
                f32::MAX,
                f32::INFINITY,
                f32::NEG_INFINITY,
                f32::NAN,
            ] {
                let mut live = StyleProps::default();
                if let Some(old) = initial {
                    live.set_resolved(id, old);
                }
                live.written = StyleMask::ALL;
                live.relative.put(id, Some((Unit::Em, 2.)));
                let mut patch = StyleProps::default();
                let input = if id == StyleId::LineHeight {
                    StyleValue::Text(format!("{}px", exact_num::Shortest(f64::from(px))).into())
                } else {
                    StyleValue::Number(f64::from(px))
                };
                let accepted = patch.set_dynamic(id, &input).is_ok();
                let mut out = vec![
                    u8::try_from(id.bit()).unwrap(),
                    live.mask.has(id) as u8,
                    accepted as u8,
                ];
                pack(&mut out, live.get(id));
                pack(&mut out, patch.get(id));
                out.push(live.set_resolved(id, px) as u8);
                pack(&mut out, live.get(id));
                words(&mut out, live.mask);
                words(&mut out, live.written);
                out.push((live.relative.get(id) == Some((Unit::Em, 2.))) as u8);
                emit("resolved", &out);
            }
        }
    }
}

mod messages {
    include!("storage_messages.inc");
}
mod resolver {
    include!("storage_resolver.inc");
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("messages") => return messages::run(),
        Some("resolve") => return resolver::run(),
        _ => {}
    }
    let stream = std::process::Command::new(std::env::current_exe().unwrap())
        .arg("messages").output().unwrap();
    assert!(stream.status.success(), "{:?}", stream.stderr);
    assert_eq!(stream.stdout, include_bytes!("storage_messages.txt").as_slice());
    let mut placed = StyleProps::default();
    assert!(placed.set_resolved(StyleId::GridColumn, 1.));
    assert!(placed.set_resolved(StyleId::GridColumn, 2.));
    assert!(!placed.set_resolved(StyleId::GridColumn, 2.));
    resolved_rows();
    retained();
    fields();
    projection(StyleMask::EMPTY, StyleMask::ALL);
    projection(StyleMask::ALL, StyleMask::EMPTY);
    projection(StyleMask::ALL, StyleMask::ALL);
    for id in StyleId::ALL {
        projection(StyleMask::of(id), StyleMask::of(id));
    }
    let mut seed = 0x4934_1231_7be9_9432u64;
    let mut next = || {
        let mut mask = StyleMask::EMPTY;
        for word in &mut mask.words {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            *word = seed;
        }
        mask
    };
    for _ in 0..32 {
        projection(next(), next());
    }
    domain();
    wire();
}
include!("storage_reference.inc");
