use crate::paint_ffi as k;

impl PaintOp {
    fn build(code: u32, a: u32, b: u32, sub: u32) -> Self {
        let mut op = [0; 6];
        assert_eq!(k::cp_paint_op(code, a, b, sub, &mut op).unwrap(), 0);
        let [field, tag, x, y, m, _] = op;
        use PaintValue as V;
        let value = match tag {
            0 => V::None,
            1 => V::Current,
            2 => V::Pair([x, y]),
            3 => V::Origin([x, y], m as u8),
            4 => V::Fit(x),
            5 => V::Index((y != 0).then_some(x as i32)),
            6 => V::Opacity(x),
            7 => V::Role(x as u8),
            8 => V::Points(x),
            9 => V::Em(x),
            10 => V::Percent(x),
            _ => unreachable!(),
        };
        Self {
            field: crate::paint_field::decode(field).unwrap(),
            value,
            apply: op,
        }
    }
    pub fn z_index(n: Option<i32>) -> Self {
        Self::build(0, n.unwrap_or(0) as u32, 0, n.is_some() as u32)
    }
    pub fn opacity(x: u32) -> Self {
        Self::build(1, x, 0, 0)
    }
    pub fn background([x, y]: [u32; 2]) -> Self {
        Self::build(2, x, y, 0)
    }
    pub fn border(i: usize, [x, y]: [u32; 2]) -> Self {
        Self::build(3, x, y, i as u32)
    }
    pub fn border_current(i: usize) -> Self {
        Self::build(4, 0, 0, i as u32)
    }
    pub fn fill(c: VectorColor) -> Self {
        Self::vector(5, c)
    }
    pub fn stroke(c: VectorColor) -> Self {
        Self::vector(6, c)
    }
    fn vector(code: u32, c: VectorColor) -> Self {
        match c {
            VectorColor::None => Self::build(code, 0, 0, 0),
            VectorColor::Current => Self::build(code, 0, 0, 1),
            VectorColor::Pair([x, y]) => Self::build(code, x, y, 2),
            VectorColor::Role(n) => Self::build(code, n.into(), 0, 3),
        }
    }
    pub fn role(f: PaintField, n: u8) -> Self {
        Self::build(7, n.into(), 0, crate::paint_field::encode(f))
    }
    pub fn tint(c: Tint) -> Self {
        match c {
            Tint::Current => Self::build(8, 0, 0, 0),
            Tint::Pair([x, y]) => Self::build(8, x, y, 1),
            Tint::Role(n) => Self::build(8, n.into(), 0, 2),
        }
    }
    pub fn symbol_rendering(x: u32) -> Self {
        Self::build(9, x, 0, 0)
    }
    pub fn fit(x: u32) -> Self {
        Self::build(10, x, 0, 0)
    }
    pub fn points(i: usize, x: u32) -> Self {
        Self::build(11, x, 0, i as u32)
    }
    pub fn em(i: usize, x: u32) -> Self {
        Self::build(12, x, 0, i as u32)
    }
    pub fn percent(i: usize, x: u32) -> Self {
        Self::build(13, x, 0, i as u32)
    }
    pub fn translate([x, y]: [u32; 2]) -> Self {
        Self::build(14, x, y, 0)
    }
    pub fn translate_percent([x, y]: [u32; 2]) -> Self {
        Self::build(15, x, y, 0)
    }
    pub fn translate_z(x: u32) -> Self {
        Self::build(16, x, 0, 0)
    }
    pub fn transform_origin([x, y]: [u32; 2], m: u8) -> Self {
        Self::build(17, x, y, m.into())
    }
    pub fn skip_transition(b: bool) -> Self {
        Self::build(18, b.into(), 0, 0)
    }
    pub fn foreground_blur(x: u32) -> Self {
        Self::build(19, x, 0, 0)
    }
    pub fn press_haptic(x: u32) -> Self {
        Self::build(20, x, 0, 0)
    }
    pub fn scale(x: u32) -> Self {
        Self::build(21, x, 0, 0)
    }
    pub fn color_scheme(x: u32) -> Self {
        Self::build(22, x, 0, 0)
    }
    pub fn accent_color(c: ScopeColor) -> Self {
        match c {
            ScopeColor::Auto => Self::build(23, 0, 0, 0),
            ScopeColor::Inherit => Self::build(23, 0, 0, 1),
            ScopeColor::Pair([x, y]) => Self::build(23, x, y, 2),
        }
    }
    pub fn caret_color(c: Option<[u32; 2]>) -> Self {
        let [x, y] = c.unwrap_or_default();
        Self::build(24, x, y, c.is_some() as u32)
    }
    pub fn glass_tint([x, y]: [u32; 2]) -> Self {
        Self::build(25, x, y, 0)
    }
    pub fn scroll_edge_effect(x: u32) -> Self {
        Self::build(26, x, 0, 0)
    }
    pub fn scroll_edge_hidden(x: u32) -> Self {
        Self::build(27, x, 0, 0)
    }
    pub fn press_opacity(x: u32) -> Self {
        Self::build(28, x, 0, 0)
    }
    pub fn press_opacity_to(x: u32) -> Self {
        Self::build(29, x, 0, 0)
    }
    pub fn press_scale(x: u32) -> Self {
        Self::build(30, x, 0, 0)
    }
    pub fn press_background_color([x, y]: [u32; 2]) -> Self {
        Self::build(31, x, y, 0)
    }
}

fn apply_scalar(
    p: &mut PaintInputs,
    op: Scalar,
    size: [f32; 2],
    row: &exact_core::scene_delta::TextNode,
) {
    let font = row.layout.map_or(16., |l| l.text.size(l.font_size));
    let mut words = [0; 4];
    assert_eq!(
        k::cp_paint_apply(
            &op.0,
            size[0].to_bits(),
            size[1].to_bits(),
            font.to_bits(),
            &mut words
        )
        .unwrap(),
        0
    );
    let [slot, t, x, y] = words;
    let pair = [x, y];
    let floats = pair.map(f32::from_bits);
    let first = Some(floats[0]);
    match slot {
        0 => p.background = pair,
        1 => p.object_fit = x,
        2 => p.symbol_rendering = x,
        4 => {
            p.tint = Some(match t {
                1 => Tint::Current,
                2 => Tint::Pair(pair),
                3 => Tint::Role(x as u8),
                _ => unreachable!(),
            })
        }
        7 => p.z_index = (t != 0).then_some(x as i32),
        8 => p.opacity = first,
        9 => p.press_haptic = x,
        10 => p.foreground_blur = first,
        11 | 12 => {
            let value = Some(match t {
                1 => VectorColor::None,
                2 => VectorColor::Current,
                3 => VectorColor::Pair(pair),
                4 => VectorColor::Role(x as u8),
                _ => unreachable!(),
            });
            if slot == 11 {
                p.fill = value
            } else {
                p.stroke = value
            }
        }
        13 => p.translate = Some(floats),
        14 => p.translate_percent = Some(floats),
        15 => p.translate_z = first,
        16 => p.scale = first,
        17 => p.skip_transition[0] = x != 0,
        18 => p.scale_origin = Some(floats),
        19 => p.color_scheme = Some(x as u8),
        20 | 21 => {
            let value = Some(match t {
                1 => ScopeColor::Auto,
                2 => ScopeColor::Inherit,
                3 => ScopeColor::Pair(pair),
                _ => unreachable!(),
            });
            if slot == 20 {
                p.accent_color = value
            } else {
                p.caret_color = value
            }
        }
        22 => p.glass_tint = Some(pair),
        23 => p.scroll_edge_effect = x as u16,
        24 => p.press_opacity = first,
        25 => p.press_opacity_to = first,
        26 => p.press_scale = first,
        27 => p.press_background_color = Some(pair),
        30 => p.scroll_edge_hidden = x as u8,
        31..=34 => {
            p.borders[slot as usize - 31] = (t != 0).then_some(pair);
            if t == 0 {
                p.roles[slot as usize - 30] = 0;
            }
        }
        35..=38 => p.corners[slot as usize - 35] = floats,
        39..=43 => p.roles[slot as usize - 39] = x as u8,
        44 => p.skip_transition[1] = x != 0,
        45 => p.placeholder = Some(pair),
        _ => unreachable!(),
    }
}
