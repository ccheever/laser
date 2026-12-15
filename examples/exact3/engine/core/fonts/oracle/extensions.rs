use exact_core::{
    style_ir::{StylePropId, StyleValue},
    CoreFault,
};
#[derive(Default)]
struct ComputedStyle {
    tokens: Vec<(u16, Option<StyleValue>)>,
    opacity_u8: u8,
}
include!("private_ext.rs");
#[path = "private_typography.rs"]
mod typography;

fn rows(data: &mut Vec<u8>, v: &ComputedStyle) {
    let r = v.typography();
    data.extend(r.spacing.to_le_bytes());
    data.extend(r.clamp.to_le_bytes());
    data.extend([
        r.whitespace,
        r.overflow,
        r.decoration,
        r.overflow_wrap,
        r.hyphens,
        r.text_wrap_style,
        r.text_box,
        r.text_transform,
        v.measurement_typography().is_some() as u8,
        v.white_space(),
        v.text_transform(),
        v.text_decoration_line(),
        v.text_overflow(),
    ]);
}

pub fn collect() {
    let mut data = vec![];
    for seed in 0..96u32 {
        let mut p = ComputedStyle::default();
        let mut child = ComputedStyle::default();
        for (i, key) in [58, 59, 60, 61, 62, 68, 69, 70, 71, 85, 86]
            .into_iter()
            .enumerate()
        {
            let val = |n: u32| match key {
                58 => StyleValue::Factor(n * 1664525),
                59 => StyleValue::Integer(n),
                60 => StyleValue::Keyword((n % 5) as u16),
                69 => StyleValue::Keyword((n % 3) as u16),
                _ => StyleValue::Keyword((n % 4) as u16),
            };
            let pos = (i + 1) as u32;
            let (parent, own) = if seed == 0 {
                (false, false)
            } else if seed <= 11 {
                (seed == pos, false)
            } else if seed <= 22 {
                (true, pos == seed - 11)
            } else {
                ((seed * pos) % 7 != 0, (seed + pos) % 3 == 0)
            };
            data.extend([key as u8, parent as u8, own as u8]);
            for (row, n, live) in [
                (&mut p, seed + pos, parent),
                (&mut child, seed + pos + 1, own),
            ] {
                let value = val(n);
                if live {
                    row.set_extension(StylePropId(key), value).unwrap();
                }
                let (tag, bits) = match value {
                    StyleValue::Keyword(n) => (12, n as u32),
                    StyleValue::Factor(n) => (13, n),
                    StyleValue::Integer(n) => (21, n),
                    _ => unreachable!(),
                };
                data.push(tag);
                data.extend(bits.to_le_bytes());
            }
        }
        rows(&mut data, &child);
        data.push(child.typography_changes(&p) as u8);
        child.finish_typography(Some(&p)).unwrap();
        rows(&mut data, &child);
        data.push(child.typography_changes(&p) as u8);
    }
    crate::save("extensions", &data);
}
