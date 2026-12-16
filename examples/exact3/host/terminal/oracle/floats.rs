// Original function bodies are included unchanged. Only the fields those
// bodies read are needed here. Each edge occupies every parameter in turn.
#[allow(dead_code)]
mod k {
    include!(env!("TERM_BINDINGS"));
}

pub struct CellRect {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}
struct Paint {
    top: f32,
    right: f32,
    bottom: f32,
    left: f32,
}
mod exact_scene {
    pub mod text {
        #[allow(dead_code)]
        pub enum WhiteSpace {
            Normal,
            Pre,
            PreWrap,
            Nowrap,
        }
    }
}
struct Para {
    white_space: exact_scene::text::WhiteSpace,
}
#[allow(dead_code)]
enum AxisOffer {
    Definite(f32),
    MinContent,
    MaxContent,
}
struct Req {
    paragraph: Para,
    width: AxisOffer,
}

include!("float_reference.inc");

fn main() {
    for x in [0.0f32, -0.0] {
        for y in [0.0f32, -0.0] {
            let (content_h, ph) = std::hint::black_box((x, y));
            let (rel_y, th, cur, block) = (1.0f32, 0.0f32, 0.0f32, "start");
            let expected = include!("float_scroll.inc");
            let got = k::term_host_scroll(rel_y, th, ph, cur, content_h, block.as_bytes()).unwrap();
            assert_eq!(got.to_bits(), expected.to_bits());
        }
    }
    let edges = [
        0.,
        -0.,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NAN,
        f32::from_bits(1),
        f32::from_bits(0x80000001),
    ];
    let mut seed = 0x2568c5a9u32;
    let mut random = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        (seed as i32 % 1_000_000) as f32 / 128.
    };
    let n = 1_000_000;
    for i in 0..n {
        let p = i % 5;
        let mut args = [random(), random(), random(), random(), random()];
        let edge = edges.get(i / 20);
        if let Some(&value) = edge {
            // Avoid overflow in the reference's checked snapped subtraction.
            args = [0., 0., 8., 16., 100.];
            args[p] = value;
        }
        let [rel_y, th, ph, cur, content_h] = args;
        let block = ["start", "end", "center", "nearest"][i / 5 % 4];
        let rust = include!("float_scroll.inc");
        let got = k::term_host_scroll(rel_y, th, ph, cur, content_h, block.as_bytes()).unwrap();
        if rust.is_nan() {
            assert!(got.is_nan(), "scroll {args:?} {block}");
        } else {
            assert_eq!(got.to_bits(), rust.to_bits(), "scroll {args:?} {block}");
        }
        let [x, y, w, h, _] = args;
        let mut dst = [0; 4];
        assert!(k::term_paint_snap_rect(x, y, w, h, &mut dst).unwrap());
        let r = snap_rect(x, y, w, h);
        assert_eq!(dst, [r.x, r.y, r.w, r.h], "snap {args:?}");
        let mut dst = [3, 4, 5, 6];
        assert!(k::term_paint_inner(&mut dst, x, y, w, h).unwrap());
        let r = inner_content_rect(
            CellRect {
                x: 3,
                y: 4,
                w: 5,
                h: 6,
            },
            Some(Paint {
                top: x,
                right: y,
                bottom: w,
                left: h,
            }),
        );
        assert_eq!(dst, [r.x, r.y, r.w, r.h], "insets {args:?}");
        let px = args[p];
        assert_eq!(k::term_measure_columns(px).unwrap(), columns(px) as u64);
        let request = Req {
            paragraph: Para {
                white_space: exact_scene::text::WhiteSpace::Normal,
            },
            width: AxisOffer::Definite(px),
        };
        let (limit, pre) = include!("float_offer.inc");
        assert!(!pre);
        let expected = (1 << 32) | u64::from(u32::try_from(limit.unwrap()).unwrap_or(u32::MAX));
        assert_eq!(k::term_measure_offer(0, 2, px).unwrap(), expected);
        let v = k::term_measure_offer(0, 2, px).unwrap();
        let actual = (v & 0x100000000 != 0).then(|| match v as u32 {
            u32::MAX => k::term_measure_columns(px).unwrap() as usize,
            n => n as usize,
        });
        assert_eq!(actual, limit);
    }
    for name in ["scroll", "snap", "insets", "definite", "pixels"] {
        println!("{name} {n}");
    }
}
