use super::{ramp, HEADING, IOS_COLUMN, ROWS};
use exact_core::{
    style_ir::{named::FontColumn, range, BodyFont, StyleValue},
    CoreFault,
    CoreFault::MalformedStyle,
};
#[derive(Default, Clone, Copy)]
struct TextPresentation {
    presence: u8,
    start: FontStart,
    precise_size: u32,
    weight: u16,
}
#[derive(Default)]
struct ComputedStyle {
    font_size: i32,
    inherits: u16,
    text: TextPresentation,
}
include!("private_start.rs");
fn fields(v: &ComputedStyle) -> [u32; 9] {
    let t = &v.text;
    [
        v.font_size as u32,
        t.precise_size,
        v.inherits.into(),
        t.presence.into(),
        t.weight.into(),
        t.start.weight.into(),
        t.start.weight_said as u32,
        t.start.leading,
        t.start.leading_kind as u32,
    ]
}
pub fn collect() {
    let mut data = vec![];
    for seed in 0..=255u32 {
        let id = (seed % 11) as u16;
        let column = (seed % 4) as u8;
        let cap = if seed & 4 == 0 { 7.5 } else { f32::MAX };
        let body = BodyFont::from_points([16., 17.6, 61., 7.5][(seed / 4 % 4) as usize]).unwrap();
        let shorthand = seed & 8 != 0;
        let own_leading = seed & 16 != 0;
        let mut style = ComputedStyle::default();
        style.inherits = 65535;
        style.text.weight = if seed & 32 != 0 { 333 } else { 0 };
        style.text.presence = if seed & 64 != 0 { 8 } else { 0 };
        style.text.start.weight_said = seed & 128 != 0;
        style.text.start.weight = 321;
        if seed % 3 == 0 {
            style.text.start.leading_kind = LeadingKind::Normal;
        }
        style.text.start.leading = 123;
        data.extend([column, id as u8, shorthand as u8, own_leading as u8]);
        data.extend(f32::to_le_bytes(cap));
        data.extend(body.points().to_le_bytes());
        for v in fields(&style) {
            data.extend(v.to_le_bytes());
        }
        start(
            &mut style,
            Start {
                column,
                font: (id, cap),
                shorthand,
                own_leading,
                body,
            },
        )
        .unwrap();
        for v in fields(&style) {
            data.extend(v.to_le_bytes());
        }
    }
    crate::save("start", &data);
    data.clear();
    for (tag, n, v) in [
        (1, (-77i32) as u32, StyleValue::Length(-77)),
        (17, 52, StyleValue::Points(52)),
        (13, 1, StyleValue::Factor(1)),
        (3, 0, StyleValue::Auto),
        (2, 9, StyleValue::Percent(9)),
    ] {
        let mut t = FontStart::default();
        let ok = t.set_leading(v).is_ok();
        data.extend([tag, t.leading_kind as u8, t.leading_flags(), ok as u8]);
        data.extend(n.to_le_bytes());
        data.extend(t.leading.to_le_bytes());
    }
    for i in [0, 1, 2, 3, 4, usize::MAX] {
        let column = FontColumn::from_index(i);
        data.extend((i as u64).to_le_bytes());
        data.extend(
            column
                .map(|v| u32::from(HEADING[v.index()]))
                .unwrap_or(u32::MAX)
                .to_le_bytes(),
        );
    }
    crate::save("column", &data);
}
