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
pub(super) fn projection(d: &Dimension) -> k::KsDimension {
    let (tag, a, b) = match d {
        Dimension::Points(v) => (2, *v, 0.),
        Dimension::Calc(p, v) => (4, *p, *v),
        Dimension::Env(..) => (5, 0., 0.),
        Dimension::Region(..) => (6, 0., 0.),
        Dimension::Segment(..) => (7, 0., 0.),
        Dimension::Viewport(..) => (8, 0., 0.),
        Dimension::Compare(_) => (9, 0., 0.),
        Dimension::Auto => (0, 0., 0.),
        Dimension::Intrinsic(_) => (1, 0., 0.),
        Dimension::Percent(v) => (3, *v, 0.),
    };
    k::KsDimension {
        tag,
        aBits: a.to_bits(),
        bBits: b.to_bits(),
        ..Default::default()
    }
}
impl Dimension {
    pub fn spaced(&self, env: &Env, cell: f32) -> Dimension {
        let mut current = std::borrow::Cow::Borrowed(self);
        let mut reply =
            k::ks_cells_request(env.cell_spaces, cell.to_bits(), &projection(self), false).unwrap();
        if reply >> 32 == 2 {
            current = std::borrow::Cow::Owned(self.resolve(env));
            reply =
                k::ks_cells_request(env.cell_spaces, cell.to_bits(), &projection(&current), true)
                    .unwrap();
        }
        if reply >> 32 == 3 {
            let Dimension::Compare(c) = current.as_ref() else {
                unreachable!()
            };
            let tree = super::calc::bridge::flattened(
                c.node().expect("resolved comparison tree"),
                Some(env),
            );
            let xy = |x: f32, y: f32| x.to_bits() as u64 | ((y.to_bits() as u64) << 32);
            let ctx = [
                2 * u64::from(env.screen.is_some()),
                0,
                xy(env.viewport_width, env.viewport_height),
                env.screen.map_or(0, |(x, y)| xy(x, y)),
                env.root_font_size.to_bits() as u64,
            ];
            reply = k::ks_cells_comparison(
                c.identity() as u64,
                cell.to_bits(),
                &tree,
                &ctx,
                &mut vec![0; tree.len() + 2],
                &mut vec![0; tree.len() / 2],
            )
            .unwrap();
        }
        match reply >> 32 {
            0 => Dimension::Points(f32::from_bits(reply as u32)),
            1 => self.clone(),
            _ => unreachable!(),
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
            3..=5 => {
                let mut reason = [0; 64];
                let index = (reply >> 32) as u32;
                let len = k::ks_cells_reason(index, &mut reason).unwrap();
                let value = EXPECTED[index as usize - 3];
                assert_eq!(&reason[..len as usize], value.as_bytes());
                value
            }
            _ => unreachable!(),
        };
        return Err(StyleValueError::WrongKind {
            style: id,
            expected,
        });
    }
}
