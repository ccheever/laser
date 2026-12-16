static COLOURED: LazyLock<Vec<StyleId>> = LazyLock::new(|| {
    StyleId::ALL
        .into_iter()
        .filter(|id| laser_style::ks_style_coloured(id.codec() as u32).unwrap())
        .collect()
});

pub(super) fn packed(c: ColorValue) -> (u32, u64) {
    match c {
        ColorValue::Fixed(a) => (0, a.0.into()),
        ColorValue::LightDark(a, b) => (1, u64::from(a.0) | (u64::from(b.0) << 32)),
        ColorValue::Role(id) => (2, id.into()),
        ColorValue::Platform(id) => (3, id.into()),
        ColorValue::Wide(id) => (4, id.into()),
        ColorValue::Moving([x, y, z], a) => (
            5,
            x as u16 as u64
                | ((y as u16 as u64) << 16)
                | ((z as u16 as u64) << 32)
                | (u64::from(a) << 48),
        ),
        ColorValue::Profiled(id) => (6, id.into()),
    }
}
impl Settle for ColorValue {
    fn settle(&mut self) {
        let (mut tag, mut bits) = packed(*self);
        let mut words = [0; 11];
        let mut v = &[][..];
        if let ColorValue::Wide(id) = self {
            if let Some(c) = super::wide(*id) {
                words[0] = c.dark.is_some() as u64;
                words[1..6].copy_from_slice(&super::pack(c.light));
                if let Some(d) = c.dark {
                    words[6..].copy_from_slice(&super::pack(d));
                }
                v = &words;
            }
        }
        assert!(laser_style::ks_settle_color(
            0,
            v,
            std::slice::from_mut(&mut tag),
            std::slice::from_mut(&mut bits)
        )
        .unwrap());
        use crate::style::Color;
        match tag {
            0 => *self = ColorValue::Fixed(Color(bits as u32)),
            1 => *self = ColorValue::LightDark(Color(bits as u32), Color((bits >> 32) as u32)),
            _ => {}
        }
    }
}
