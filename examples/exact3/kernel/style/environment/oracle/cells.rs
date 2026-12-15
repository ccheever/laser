use laser_style as k;
pub fn border(widths: [f32; 4]) -> [f32; 4] {
    std::array::from_fn(|i| {
        f32::from_bits(k::ks_style_cells_border(widths[i].to_bits(), i as u32).unwrap())
    })
}
pub fn space(px: f32, cell: f32) -> f32 {
    f32::from_bits(k::ks_style_cells_space(px.to_bits(), cell.to_bits()).unwrap())
}
pub fn gap(env: &Env, px: f32, cell: f32) -> f32 {
    f32::from_bits(k::ks_style_cells_gap(env.cell_spaces, px.to_bits(), cell.to_bits()).unwrap())
}
impl Dimension {
    pub fn spaced(&self, env: &Env, cell: f32) -> Dimension {
        let (tag, a, b, mask) = match self.resolve(env) {
            Dimension::Points(v) => (2, v, 0., 0),
            Dimension::Calc(p, v) => (4, p, v, 0),
            Dimension::Compare(c) if env.cell_spaces => {
                let a = c.value(env, Some(0.0));
                let b = c.value(env, Some(1e4));
                (
                    9,
                    a.unwrap_or_default(),
                    b.unwrap_or_default(),
                    u32::from(a.is_some()) + 2 * u32::from(b.is_some()),
                )
            }
            _ => (0, 0., 0., 0),
        };
        match u32::try_from(
            k::ks_dimension_spaced(
                env.cell_spaces,
                cell.to_bits(),
                tag,
                a.to_bits(),
                b.to_bits(),
                mask,
            )
            .unwrap(),
        ) {
            Ok(n) => Dimension::Points(f32::from_bits(n)),
            Err(_) => self.clone(),
        }
    }
}
pub fn parse(text: &str) -> Option<f32> {
    let bits = k::ks_style_cells_parse(text.as_bytes()).unwrap();
    (bits != u32::MAX).then(|| f32::from_bits(bits))
}
pub fn of(id: StyleId, value: &StyleValue) -> Result<Option<StyleValue<'static>>, StyleValueError> {
    let (flag, s) = match value {
        StyleValue::Text(s) => (true, s.as_bytes()),
        _ => (false, &[][..]),
    };
    let mut dst = vec![0; 32];
    loop {
        let reply = k::ks_style_cells_of(id as u32, flag, s, &mut dst).unwrap();
        let n = reply as u32;
        let expected = match reply >> 32 {
            0 => return Ok(None),
            1 => return Ok(Some(StyleValue::Number(f32::from_bits(n) as f64))),
            2 if n as usize > dst.len() => {
                dst.resize(n as usize, 0);
                continue;
            }
            2 => {
                dst.truncate(n as usize);
                return Ok(Some(StyleValue::Text(
                    String::from_utf8(dst).unwrap().into(),
                )));
            }
            3 => "no length: `ch` and `lh` are lengths",
            4 => "px: `ch` and `lh` are not built on this row",
            5 => "a nonnegative length",
            _ => unreachable!(),
        };
        return Err(StyleValueError::WrongKind {
            style: id,
            expected,
        });
    }
}
