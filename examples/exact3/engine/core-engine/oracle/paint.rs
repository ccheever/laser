// The nested tests use this forwarding version, which records their actual calls.
use exact_core::style_ir::{BorderPaint, ComputedStyle};
use exact_core_plan::paint::PaintInputs;
use exact_scene::{Paint, Sides};

include!(concat!(env!("CE_ORACLE"), "/adapter/row.rs"));
include!(concat!(env!("CE_WORK"), "/private_tests.rs"));

fn record(input: &[u32], status: u32, output: &[u32]) {
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(std::env::var("CE_PAINT_ROWS").unwrap())
        .unwrap();
    writeln!(f, "[{:?}, {}, {:?}]", input, status, output).unwrap();
}

fn paint<const BORDERS: bool>(
    sides: &mut Sides,
    node: u32,
    border: BorderPaint,
    style: &ComputedStyle,
    selected: Option<&PaintInputs<'_>>,
    text: bool,
    symbol: bool,
) -> Result<Option<Paint>, String> {
    let src = marshal::<BORDERS>(node, border, style, selected, text, symbol);
    let result =
        crate::border::paint::<BORDERS>(sides, node, border, style, selected, text, symbol);
    let mut dst = [0; 31];
    let mut status = 0;
    match &result {
        Ok(Some(p)) => {
            status = 1;
            dst[..23].copy_from_slice(&[
                p.node,
                p.background_light,
                p.background_dark,
                p.top.to_bits(),
                p.top_light,
                p.top_dark,
                p.right.to_bits(),
                p.right_light,
                p.right_dark,
                p.bottom.to_bits(),
                p.bottom_light,
                p.bottom_dark,
                p.left.to_bits(),
                p.left_light,
                p.left_dark,
                p.top_left_x.to_bits(),
                p.top_left_y.to_bits(),
                p.top_right_x.to_bits(),
                p.top_right_y.to_bits(),
                p.bottom_right_x.to_bits(),
                p.bottom_right_y.to_bits(),
                p.bottom_left_x.to_bits(),
                p.bottom_left_y.to_bits(),
            ]);
        }
        Ok(None) => (),
        Err(e) if e == "unknown scene colour role" => status = 4,
        Err(e) if e == "border needs a scene colour role" => status = 5,
        Err(e) => panic!("{e}"),
    }
    #[cfg(not(exact_no_scene_colours))]
    {
        use exact_scene::{ColourRoles, Side};
        if let Some((r, _)) = ColourRoles::of(sides).get(&u64::from(node)) {
            if status < 4 && (status == 1 || r.text as u32 != 0 || r.symbol_tint as u32 != 0) {
                status |= 2;
                dst[23..].copy_from_slice(&[
                    r.background as u32,
                    r.top as u32,
                    r.right as u32,
                    r.bottom as u32,
                    r.left as u32,
                    r.text as u32,
                    r.symbol_tint as u32,
                    r.inset,
                ]);
            }
        }
    }
    record(&src, status, &dst);
    result
}

#[test]
fn more_paint() {
    let mut seed = 0x692eb90bu32;
    for i in 0..36 {
        let mut style = ComputedStyle::default();
        let mut border = BorderPaint::default();
        let mut p = PaintInputs::default();
        for j in 0..4 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            border.widths[j] = [0, (-0.0f32).to_bits(), 1f32.to_bits(), seed][i.min(3)];
            border.colours[j] = (seed, !seed);
            if i % 3 == 0 {
                border.roles |= 1 << j;
            }
            if i % 4 == 0 {
                style.border_style[j] = 3;
            }
            if i % 5 == 0 {
                p.borders[j] = Some([seed, !seed]);
            }
            if i % 7 == 0 {
                p.roles[j + 1] = 44;
            }
            if i % 11 == 0 {
                p.roles[j + 1] = 45;
            }
        }
        match i {
            0 => p.background = [0x00ff00ff, 0],
            1 => p.corners[3][0] = 1.0,
            2 => p.roles[0] = 13,
            3 => p.roles[0] = 255,
            4 => p.roles[1] = 2,
            _ => (),
        }
        let mut sides = Sides::default();
        if i == 17 {
            let _ = paint::<false>(&mut sides, i as u32, border, &style, Some(&p), false, false);
        } else {
            let _ = paint::<true>(&mut sides, i as u32, border, &style, Some(&p), false, false);
        }
    }
}
