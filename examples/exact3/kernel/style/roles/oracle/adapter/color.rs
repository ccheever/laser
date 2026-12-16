use k::KsPackedColor as Packed;
fn pack(value: Option<ColorValue>) -> Packed {
    use ColorValue::*;
    let (tag, bits) = match value {
        Some(Fixed(a)) => (0, a.0.into()),
        Some(LightDark(a, b)) => (1, u64::from(a.0) | (u64::from(b.0) << 32)),
        Some(Role(i)) => (2, i.into()),
        Some(Platform(i)) => (3, i.into()),
        Some(Wide(i)) => (4, i.into()),
        Some(Moving([a, b, c], d)) => (
            5,
            u64::from(a as u16)
                | (u64::from(b as u16) << 16)
                | (u64::from(c as u16) << 32)
                | (u64::from(d) << 48),
        ),
        Some(Profiled(i)) => (6, i.into()),
        None => (7, 0),
    };
    Packed { tag, bits }
}
fn unpack(Packed { tag, bits }: Packed) -> Option<ColorValue> {
    use ColorValue::*;
    Some(match tag {
        0 => Fixed(Color(bits as u32)),
        1 => LightDark(Color(bits as u32), Color((bits >> 32) as u32)),
        2 => Role(bits as u8),
        3 => Platform(bits as u16),
        4 => Wide(bits as u16),
        5 => Moving(
            [bits as i16, (bits >> 16) as i16, (bits >> 32) as i16],
            (bits >> 48) as u8,
        ),
        6 => Profiled(bits as u16),
        7 => return None,
        _ => unreachable!(),
    })
}
