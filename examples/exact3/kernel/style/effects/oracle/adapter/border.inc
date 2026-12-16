fn style_tag(s: BorderStyle) -> u32 {
    match s {
        BorderStyle::None => 0,
        BorderStyle::Hidden => 1,
        BorderStyle::Solid => 2,
        BorderStyle::Inset => 3,
        BorderStyle::Dotted => 4,
        BorderStyle::Dashed => 5,
    }
}

fn paint_side(style: BorderStyle, side: u32, color: Option<ColorValue>, current: ColorValue) -> ColorValue {
    use super::fx::{pack, unpack};
    let (rows, _) = color.map(super::fx::resources).unwrap_or_default();
    let mut words = Vec::new();
    if let Some(ColorValue::Wide(id)) = color {
        if let Some(w) = super::wide::wide(id) {
            for half in std::iter::once(w.light).chain(w.dark) {
                words.extend(half.c.map(f64::to_bits));
                words.extend([half.alpha.to_bits(),half.space as u64]);
            }
        }
    }
    let mut text = vec![0; 96];
    let mut paint;
    loop {
        paint = laser_style::ks_fx_prepare(style_tag(style), side, pack(color), pack(Some(current)),
            super::fx::neutral(), &rows, &words, &mut text).unwrap();
        if paint.status != 2 { break }
        text.resize(paint.size as usize, 0);
    }
    let id = match paint.status {
        0 => u32::MAX,
        1 => match super::wide::parse_wide(std::str::from_utf8(&text[..paint.size as usize]).unwrap()) {
            Some(ColorValue::Wide(id)) => u32::from(id),
            None => u32::MAX,
            _ => unreachable!(),
        },
        _ => unreachable!(),
    };
    unpack(laser_style::ks_fx_publish_border(&paint,id).unwrap()).unwrap()
}
