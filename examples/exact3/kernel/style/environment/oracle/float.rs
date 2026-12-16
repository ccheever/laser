// Run this same program against stock and the overlay. Keep the bit
// patterns of every answer, including NaNs and the sign of a zero.
use exact_kernel_style::{
    style::{cells, env, probe_decode, probe_wide},
    ButtonFonts, ControlFont, ControlTextStyles, Dimension, Env, Offer, Rect, SegmentVar,
};
use std::io::Write;

fn main() {
    let count: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut dst = std::io::BufWriter::new(std::io::stdout().lock());
    let mut state = 0x5ba771813139278fu64;
    let special = [
        0, 0x80000000, 0x7f800000, 0xff800000, 0x7fc00001, 1, 0x80000001, 0x7f7fffff, 0x3f800000,
        0xbf800000,
    ];
    let (mut measured, mut differing, mut worst) = (0u64, 0u64, 0u64);
    env::link();
    for i in 0..count {
        let mut next = |slot: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let bits = if i < 100 {
                special[(i as usize + slot) % special.len()]
            } else {
                (state >> 16) as u32
            };
            f32::from_bits(bits)
        };
        let mut values: [f32; 64] = std::array::from_fn(&mut next);
        if (100..125).contains(&i) {
            let inputs = [0x7f800000, 0xff800000, 0x7fc00001, 0xffc00030, 0x7f800011];
            let j = i as usize - 100;
            values[0] = f32::from_bits(inputs[j / 5]);
            values[1] = values[0];
            values[2] = f32::from_bits(inputs[j % 5]);
            values[3] = values[2];
        }
        let [x, y, w, h] = [values[0], values[1], values[2], values[3]];
        let r = Rect::new(x, y, w, h);
        let mut words = Vec::<u32>::new();
        let mut put = |n: f32| words.push(n.to_bits());
        for v in [r.x, r.y, r.width, r.height, r.is_finite() as u8 as f32] {
            put(v)
        }
        for v in SegmentVar::ALL {
            put(v.of(&r))
        }
        for v in env::TitleBarVar::ALL {
            put(v.of(&r))
        }
        let e = Env::new(x, y, w, h);
        for edge in env::Edge::ALL {
            put(e.inset(edge))
        }
        let mut e = e
            .with_segments(2, 1, vec![r, r])
            .with_insets(values[4], values[5], values[6], values[7])
            .with_viewport(Offer::definite(values[8], values[9]))
            .with_screen(Some((values[10], values[11])))
            .with_titlebar_area(Some(r))
            .with_regions(Some(std::array::from_fn(|j| {
                std::array::from_fn(|k| values[12 + j * 4 + k])
            })));
        e.local = Some(values[32..36].try_into().unwrap());
        e.root_local = Some(values[36..40].try_into().unwrap());
        e.root_font_size = values[40];
        e.border_scale = Some(values[41]);
        let font = |j: usize| ControlFont {
            family: "ſans".into(),
            family_id: 55,
            size: values[j],
            weight: 500,
            style: Default::default(),
        };
        e.control_text_styles = Some(ControlTextStyles {
            field: font(42),
            textarea: font(43),
            button: font(44),
        });
        e.button_fonts = Some(ButtonFonts {
            mini: Some(font(45)),
            small: Some(font(46)),
            medium: Some(font(47)),
            large: Some(font(48)),
        });
        let e = e.clone();
        let (sx, sy) = e.screen.unwrap();
        for n in [
            e.viewport_width,
            e.viewport_height,
            sx,
            sy,
            e.root_font_size,
            e.border_scale.unwrap(),
            e.is_finite() as u8 as f32,
        ] {
            put(n)
        }
        let c = e.control_text_styles.as_ref().unwrap();
        let b = e.button_fonts.as_ref().unwrap();
        for f in [
            &c.field,
            &c.textarea,
            &c.button,
            b.mini.as_ref().unwrap(),
            b.small.as_ref().unwrap(),
            b.medium.as_ref().unwrap(),
            b.large.as_ref().unwrap(),
        ] {
            put(f.size)
        }
        let point = |d: Dimension| match d {
            Dimension::Points(v) => v,
            _ => panic!("expected points"),
        };
        for edge in env::Edge::ALL {
            put(e.inset(edge));
            put(e.root_inset(edge));
            put(e.local_inset(edge));
            put(point(Dimension::Env(edge, values[49]).resolve(&e)));
            for region in env::Region::ALL {
                put(e.region_inset(region, edge));
                put(point(
                    Dimension::Region(region, edge, values[50]).resolve(&e),
                ));
            }
        }
        for v in env::TitleBarVar::ALL {
            put(e.titlebar(v).unwrap())
        }
        let mut css = String::new();
        for v in SegmentVar::ALL {
            put(v.of(e.segment(1, 0).unwrap()));
            put(point(Dimension::Segment(v, 1, 0, values[51]).resolve(&e)));
            let wide = probe_wide(v, 1, 0, &e).unwrap().to_bits();
            dst.write_all(&wide.to_le_bytes()).unwrap();
            env::css(v, 1, 0, values[52], &mut css);
            let Some(Dimension::Segment(_, _, _, n)) = probe_decode(v as u8 + 8, values[53], 1, 0)
            else {
                panic!("decode")
            };
            put(n);
        }
        for n in cells::border([values[54], values[55], values[56], values[57]]) {
            put(n)
        }
        let cell = values[59];
        let px = values[58];
        for (x, y) in [(px, cell), (px, 8.), (8., cell), (0., cell)] {
            let argument = (f64::from(x) / f64::from(y)).abs() - 0.5;
            let reference = libm::ceil(argument);
            let host = argument.ceil();
            measured += 1;
            if host.to_bits() != reference.to_bits() && !(host.is_nan() && reference.is_nan()) {
                differing += 1;
                worst = worst.max(host.to_bits().abs_diff(reference.to_bits()));
            }
            let n = reference.max(0.);
            let want = if n == 0. {
                0.
            } else {
                ((n * f64::from(y)) as f32).copysign(x)
            };
            let actual = cells::space(x, y);
            assert!(
                want.to_bits() == actual.to_bits() || want.is_nan() && actual.is_nan(),
                "libm space {i} {x:?} {y:?}"
            );
            put(actual);
            put(cells::gap(&e, x, y));
            let on = e.with_cell_spaces(true);
            put(cells::gap(&on, x, y));
            put(point(Dimension::Points(x).spaced(&on, y)));
            put(point(Dimension::Calc(-0., x).spaced(&on, y)));
        }
        for n in words {
            dst.write_all(&n.to_le_bytes()).unwrap()
        }
        dst.write_all(&u32::try_from(css.len()).unwrap().to_le_bytes())
            .unwrap();
        dst.write_all(css.as_bytes()).unwrap();
    }
    dst.flush().unwrap();
    eprintln!("ceil {measured} {differing} {worst}");
}
