use exact_core::style_ir::{apply_text_transform, named::*, BodyFont, StyleValue, TypographyRows};
struct Row {
    sizes: [f32; BODY_COUNT],
    ios_pitches: [f32; BODY_COUNT],
    weights: [u16; 4],
    leading: [u32; 4],
}
include!("fonts.rs");
include!("ramp.rs");

fn sample(n: Option<f32>) -> u64 {
    n.map(|v| u64::from(v.to_bits())).unwrap_or(1 << 63)
}

pub fn collect() {
    let mut data = vec![];
    for (name, alias) in NAMES {
        data.extend(format!("-exact-{name}\0{alias}\0").bytes());
    }
    for value in BODIES {
        data.extend(value.to_le_bytes());
    }
    for row in &ROWS {
        for v in row.sizes {
            data.extend(v.to_le_bytes());
        }
    }
    for row in &ROWS {
        for v in row.ios_pitches {
            data.extend(v.to_le_bytes());
        }
    }
    for row in &ROWS {
        for v in row.weights {
            data.extend(u32::from(v).to_le_bytes());
        }
    }
    for row in &ROWS {
        for v in row.leading {
            data.extend(v.to_le_bytes());
        }
    }
    for row in LENGTHS {
        for v in row {
            data.extend(v.to_le_bytes());
        }
    }
    for v in HEADING {
        data.extend(u32::from(v).to_le_bytes());
    }
    for v in BUTTON_SIZE {
        data.extend(v.to_le_bytes());
    }
    for pair in CONTROL_SIZES {
        for v in pair {
            data.extend(v.to_le_bytes());
        }
    }
    for (a, b) in INSET_SHADES {
        data.extend(a.to_le_bytes());
        data.extend(b.to_le_bytes());
    }
    data.push(IOS_COLUMN as u8);
    super::save("schema", &data);
    data.clear();
    let mut bodies = vec![1. / 256., 1. / 64., 17.6, 128., 3355443.];
    for b in BODIES {
        bodies.extend([b.next_down(), b, b.next_up(), b + 1. / 64.]);
    }
    for b in bodies {
        for id in 0..=NAMES.len() {
            let body = BodyFont::from_points(b).unwrap();
            let end = sample(size(id as u16, body));
            let length = sample(LENGTHS.get(id).map(|row| ramp(row, b)));
            data.extend((id as u32).to_le_bytes());
            data.extend(b.to_le_bytes());
            data.extend(end.to_le_bytes());
            data.extend(length.to_le_bytes());
        }
    }
    super::save("named", &data);
    data.clear();
    for kind in [
        LeadingKind::Fallback,
        LeadingKind::Shorthand,
        LeadingKind::Number,
        LeadingKind::Points,
        LeadingKind::Normal,
    ] {
        for v in [0f32, -0., 1.25, 17.625, f32::MAX] {
            for b in [-0f32, 1., 17.6, 65536.] {
                let font = FontStart {
                    leading_kind: kind,
                    leading: v.to_bits(),
                    ..Default::default()
                };
                data.extend((kind as u32).to_le_bytes());
                data.extend(v.to_le_bytes());
                data.extend(b.to_le_bytes());
                data.extend(sample(font.line_height(b)).to_le_bytes());
            }
        }
    }
    super::save("leading", &data);
    data.clear();
    for id in [0u16, 10, 11, 65535] {
        for cap in [
            0.,
            -0.,
            f32::from_bits(1),
            -1.,
            1.,
            f32::MAX,
            f32::INFINITY,
            f32::NAN,
        ] {
            let ok = StyleValue::CappedFont(id, cap.to_bits())
                .named_font()
                .is_some();
            data.extend((id as u32).to_le_bytes());
            data.extend(cap.to_le_bytes());
            data.push(ok as u8);
        }
    }
    super::save("caps", &data);
    data.clear();
    for s in [
        "",
        "a",
        "A",
        "two-word_dog2cat",
        "1a z",
        "Ö ßä",
        "δΣ ΣΣ",
        "AΣ\u{301}B",
        "AΣ\u{301}",
        "İ æ ﬃ",
        "𐐨你好 ø",
        "a\0b",
        "a.λ!ǳ",
        "😀x",
    ] {
        for op in [0, 1, 2, 3, 4, 255] {
            let text = apply_text_transform(s, op);
            data.extend([
                op,
                s.len() as u8,
                text.len() as u8,
                matches!(text, std::borrow::Cow::Borrowed(_)) as u8,
            ]);
            data.extend(s.as_bytes());
            data.extend(text.as_bytes());
        }
    }
    super::save("transform", &data);
    data.clear();
    for text_box in 0..=255 {
        let t = TypographyRows {
            text_box,
            ..Default::default()
        };
        data.extend([t.text_box_trim(), t.text_box_edge()]);
        data.extend((f32::from(text_box) / 255.).to_le_bytes());
    }
    super::save("rows", &data);
}

pub fn names() -> Vec<String> {
    let mut v = vec!["-exact-".to_owned(), "-1em".to_owned(), "-0px".to_owned()];
    for (name, alias) in NAMES {
        v.push(format!(" -EXACT-{}\t", name.to_uppercase()));
        if !alias.is_empty() {
            v.push(alias.to_string());
        }
    }
    v
}
pub mod start { include!("start.rs"); }
