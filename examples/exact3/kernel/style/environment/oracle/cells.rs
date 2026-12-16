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
    f32::from_bits(
        k::ks_cells_gap_env(&super::env::snapshot(env).0, px.to_bits(), cell.to_bits()).unwrap(),
    )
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
        comparison: u32::from(matches!(d, Dimension::Compare(_))),
        aBits: a.to_bits(),
        bBits: b.to_bits(),
        ..Default::default()
    }
}
impl Dimension {
    pub fn spaced(&self, env: &Env, cell: f32) -> Dimension {
        let (header, words) = super::env::snapshot(env);
        let mut current = std::borrow::Cow::Borrowed(self);
        let mut reply =
            k::ks_cells_basis(&header, cell.to_bits(), &projection(self), false).unwrap();
        if reply >> 32 == 2 {
            current = std::borrow::Cow::Owned(self.resolve(env));
            reply =
                k::ks_cells_basis(&header, cell.to_bits(), &projection(&current), true).unwrap();
        }
        if reply >> 32 == 3 {
            let Dimension::Compare(c) = current.as_ref() else {
                unreachable!()
            };
            let tree = super::calc::bridge::flattened(
                c.node().expect("resolved comparison tree"),
                Some(env),
            );
            reply = k::ks_cells_evaluate(
                &header,
                &words,
                c.identity() as u64,
                cell.to_bits(),
                &tree,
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
    let mut raw = k::KsStyleValue::default();
    let mut error = k::KsError::default();
    let mut bytes = &[][..];
    raw.tag = match value {
        StyleValue::Number(n) => {
            raw.bits = n.to_bits();
            0
        }
        StyleValue::Text(s) => {
            bytes = s.as_bytes();
            1
        }
        StyleValue::Percent(n) => {
            raw.bits = n.to_bits();
            2
        }
        StyleValue::Auto => 3,
        StyleValue::Vec2(x, y) => {
            raw.xBits = x.to_bits();
            raw.yBits = y.to_bits();
            4
        }
    };
    let mut dst = vec![0; 32];
    loop {
        let reply = k::ks_cells_convert(id as u32, &mut raw, bytes, &mut dst, &mut error).unwrap();
        let n = usize::try_from(reply & u64::from(u32::MAX)).unwrap();
        match reply >> 32 {
            0 => return Ok(None),
            1 => return Ok(Some(StyleValue::Number(f64::from_bits(raw.bits)))),
            2 if n > dst.len() => dst.resize(n, 0),
            2 => {
                dst.truncate(n);
                return Ok(Some(StyleValue::Text(
                    String::from_utf8(dst).unwrap().into(),
                )));
            }
            3 => {
                assert_eq!((error.domain, error.tag), (3, 0));
                let mut reason = [0; 64];
                let len = k::ks_cells_reason(error.detail, &mut reason).unwrap();
                let expected = EXPECTED[error.detail as usize - 3];
                assert_eq!(
                    expected.as_bytes(),
                    &reason[..usize::try_from(len).unwrap()]
                );
                return Err(StyleValueError::WrongKind {
                    style: StyleId::ALL[error.row as usize],
                    expected,
                });
            }
            _ => unreachable!(),
        }
    }
}
