// Harvest both representations without linking the candidate.
use exact_kernel_style::{
    gradient::{color_text, ColorText},
    style::roles,
    Color, ColorValue,
};

fn packed(v: ColorValue, buf: &mut Vec<u8>) {
    let (tag, bits) = match v {
        ColorValue::Fixed(c) => (0, u64::from(c.0)),
        ColorValue::LightDark(a, b) => (1, u64::from(a.0) | u64::from(b.0) << 32),
        ColorValue::Role(id) => (2, u64::from(id)),
        ColorValue::Platform(id) => (3, u64::from(id)),
        ColorValue::Wide(id) => (4, u64::from(id)),
        ColorValue::Moving(c, a) => (
            5,
            u64::from(c[0] as u16)
                | u64::from(c[1] as u16) << 16
                | u64::from(c[2] as u16) << 32
                | u64::from(a) << 48,
        ),
        ColorValue::Profiled(id) => (6, u64::from(id)),
    };
    buf.push(tag);
    buf.extend(bits.to_le_bytes());
}
fn emit(v: ColorValue, neutral: bool) {
    let mut buf = vec![u8::from(neutral)];
    packed(v, &mut buf);
    packed(v.fallback(), &mut buf);
    for dark in [false, true] {
        buf.extend(v.resolve(dark).0.to_le_bytes());
    }
    for mode in [ColorText::Css, ColorText::Wire] {
        let mut text = String::new();
        color_text(&mut text, v, mode);
        buf.extend(u16::try_from(text.len()).unwrap().to_le_bytes());
        buf.extend(text.bytes());
    }
    for x in buf {
        print!("{x:02x}");
    }
    println!();
}
fn main() {
    let session = roles::Roles::new(vec![]);
    let _guard = roles::bind(&session);
    for (column, neutral) in [
        (roles::Column::Apple, false),
        (roles::Column::Neutral, true),
    ] {
        roles::set_column(column);
        for i in 0..=255 {
            if roles::role_of(i).is_some() || i == 255 {
                emit(ColorValue::Role(i), neutral);
            }
        }
    }
    for v in [
        ColorValue::Fixed(Color(0)),
        ColorValue::Fixed(Color(0x123456ff)),
        ColorValue::LightDark(Color(0x01020304), Color(0xff00ff00)),
        ColorValue::Moving([0, 2048, -1024], 255),
        ColorValue::Moving([i16::MIN, i16::MAX, 1], 17),
        ColorValue::Platform(u16::MAX),
        ColorValue::Wide(u16::MAX),
        ColorValue::Profiled(u16::MAX),
    ] {
        emit(v, false);
    }
}
