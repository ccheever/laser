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
    let step = |event, reply| {
        laser_style::ks_fx_border(style_tag(style), side, pack(color), pack(Some(current)),
                                 event, pack(reply)).unwrap()
    };
    let mut result = step(0, None);
    if result.tag == 8 {
        result = match super::wide::wide(result.bits as u16) {
            None => step(3, None),
            Some(w) => {
                let mut halves = [0; 10];
                let mut used = 0;
                for half in std::iter::once(w.light).chain(w.dark) {
                    let [x,y,z] = half.c.map(f64::to_bits);
                    halves[used..used+5].copy_from_slice(&[x,y,z,half.alpha.to_bits(),half.space as u64]);
                    used += 5;
                }
                let text = super::fx::render(|dst| {
                    laser_style::ks_fx_inset_css(side, &halves[..used], dst).unwrap()
                });
                assert!(!text.is_empty());
                step(2, super::wide::parse_wide(&text))
            }
        };
    }
    if result.tag == 7 {
        result = step(1, Some(color.unwrap().fallback()));
    }
    unpack(result).unwrap()
}
