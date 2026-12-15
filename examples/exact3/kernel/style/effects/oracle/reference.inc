use exact_kernel_style::{
    style::{
        self as st, space, stroke, symbols::SymbolPalette, BackdropFilter, BackdropOp, BoxShadows,
        TextShadow,
    },
    BorderStyle, Color, ColorValue, Env, StyleId, StyleProps, StyleValue, StyleValueError,
};
type Row = ([u32; 5], Option<ColorValue>);
fn paint(kind: u32, s: &str) -> Result<Vec<Row>, &'static str> {
    Ok(match kind {
        1 => BoxShadows::check(s)?
            .shadows()
            .iter()
            .map(|b| {
                (
                    [
                        b.inset as u32,
                        b.offset.x.to_bits(),
                        b.offset.y.to_bits(),
                        b.blur.to_bits(),
                        b.spread.to_bits(),
                    ],
                    Some(b.color),
                )
            })
            .collect(),
        2 => TextShadow::check(s)?
            .shadow()
            .into_iter()
            .map(|b| {
                (
                    [
                        0,
                        b.offset.x.to_bits(),
                        b.offset.y.to_bits(),
                        b.blur.to_bits(),
                        0,
                    ],
                    b.color,
                )
            })
            .collect(),
        3 => {
            let (width, c) = stroke::parse(s)?;
            vec![([0, width.to_bits(), 0, 0, 0], c)]
        }
        4 => SymbolPalette::parse(s)
            .ok_or("palette")?
            .0
            .iter()
            .map(|&c| ([0; 5], Some(c)))
            .collect(),
        _ => unreachable!(),
    })
}
fn ops(v: &BackdropFilter) -> Vec<u32> {
    v.0.iter()
        .flat_map(|op| match op {
            BackdropOp::Blur(n) => [2, n.to_bits()],
            BackdropOp::Saturate(n) => [10, n.to_bits()],
        })
        .collect()
}
fn vector(kind: u32, s: &str) -> Option<[u32; 5]> {
    let mut v = [0.; 5];
    match kind {
        1 => match st::ks_velocity(s) {
            Ok(t) => {
                v[0] = t.x;
                v[1] = t.y
            }
            Err(StyleValueError::WrongKind {
                style: StyleId::TranslateVelocity,
                expected: "two finite numbers, x and y velocity in CSS px/s",
            }) => return None,
            _ => panic!("{s:?}"),
        },
        2 => {
            let (a, d) = space::rotate(s)?;
            v[..3].copy_from_slice(&a);
            v[3] = d
        }
        3 => v[..3].copy_from_slice(&space::RotateAxis::parse(s)?.0),
        4 => {
            let pos = space::translate(s);
            let z = space::translate_z(s);
            assert_eq!(pos.is_some(), z.is_some(), "{s:?}");
            let (l, p) = pos?;
            v = [l.x, l.y, p.x, p.y, z?]
        }
        5 => v[0] = space::perspective(s)?,
        6 => v[0] = space::font_stretch(s)?,
        _ => unreachable!(),
    }
    Some(v.map(f32::to_bits))
}
const IDS: [StyleId; 7] = [
    StyleId::TranslateVelocity,
    StyleId::Rotate,
    StyleId::TranslateZ,
    StyleId::Perspective,
    StyleId::SymbolValue,
    StyleId::TextStrokeWidth,
    StyleId::FontStretch,
];
const STYLES: [BorderStyle; 6] = [
    BorderStyle::None,
    BorderStyle::Hidden,
    BorderStyle::Solid,
    BorderStyle::Inset,
    BorderStyle::Dotted,
    BorderStyle::Dashed,
];
fn border(
    props: &mut StyleProps,
    env: &mut Env,
    tag: usize,
    x: f32,
    cells: bool,
    scale: Option<f32>,
) -> [f32; 4] {
    let a = STYLES[tag];
    props.border_style_top = a;
    props.border_style_right = a;
    props.border_style_bottom = a;
    props.border_style_left = a;
    props.border_width_top = x;
    props.border_width_right = x;
    props.border_width_bottom = x;
    props.border_width_left = x;
    env.cell_borders = cells;
    env.border_scale = scale;
    props.border_widths_in(env)
}
fn typed(tag: u32, x: f64, s: &str) -> StyleValue<'_> {
    match tag {
        1 => StyleValue::Number(x),
        2 => StyleValue::Percent(x),
        3 => StyleValue::Text(s.into()),
        _ => StyleValue::Auto,
    }
}
