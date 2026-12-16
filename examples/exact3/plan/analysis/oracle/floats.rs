use super::{a, k, Rng};
use exact_plan::{Opcode, Value};

fn bits(x: f64) -> u64 {
    if x.is_nan() {
        f64::NAN.to_bits()
    } else {
        x.to_bits()
    }
}

fn numeric(value: Option<Value>) -> (bool, u64) {
    match value {
        Some(Value::Number(x)) => (false, bits(x)),
        Some(Value::Option(Some(x))) => (true, bits(x.as_number().unwrap())),
        _ => panic!("missing numeric field"),
    }
}

fn cells(v: Vec<[f64; 4]>) -> Vec<[u64; 4]> {
    v.into_iter().map(|cell| cell.map(bits)).collect()
}

pub fn compare() {
    use a::viewport_reads as left;
    use k::viewport_reads as right;
    let mut random = Rng(0xface7150);
    let edges = [
        0.0,
        -0.0,
        1.0,
        -1.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(0xfff8000000000032),
        f64::from_bits(1),
        -f64::from_bits(1),
        f64::MIN_POSITIVE,
        f64::MAX,
    ];
    let mut count = 0;
    for x in edges
        .into_iter()
        .chain((0..4096).map(|_| f64::from_bits(random.next())))
    {
        let mut v = a::viewport::Viewport::sized(x, x);
        let mut w = k::viewport::Viewport::sized(x, x);
        assert_eq!(
            [bits(v.width), bits(v.height)],
            [bits(w.width), bits(w.height)],
            "sized {x:?}"
        );
        v.device_pixel_ratio = Some(x);
        w.device_pixel_ratio = Some(x);
        v.keyboard_height = x;
        w.keyboard_height = x;
        for fact in ["width", "height", "devicePixelRatio", "keyboardHeight"] {
            assert_eq!(
                numeric(v.field(fact)),
                numeric(w.field(fact)),
                "{fact} {x:?}"
            );
        }
        for i in 0..4 {
            let mut l = a::viewport::Viewport::default();
            let mut r = k::viewport::Viewport::default();
            match i {
                0 => {
                    l.width = x;
                    r.width = x;
                }
                1 => {
                    l.height = x;
                    r.height = x;
                }
                2 => {
                    l.device_pixel_ratio = Some(x);
                    r.device_pixel_ratio = Some(x);
                }
                _ => {
                    l.keyboard_height = x;
                    r.keyboard_height = x;
                }
            }
            assert_eq!(
                l.validate().is_ok(),
                r.validate().is_ok(),
                "validate {i} {x:?}"
            );
        }
        for (width, height, gap) in [(x, 100., 0.), (100., x, 0.), (100., 100., x)] {
            assert_eq!(
                a::viewport::even_segments(width, height, 2, 2, gap).map(cells),
                k::viewport::even_segments(width, height, 2, 2, gap).map(cells),
                "grid {width:?} {height:?} {gap:?}"
            );
        }
        for op in [
            Opcode::Lt,
            Opcode::Le,
            Opcode::Gt,
            Opcode::Ge,
            Opcode::Eq,
            Opcode::Ne,
        ] {
            for y in [0., x] {
                let fact = "width";
                let lc = left::Constant::Number(y);
                let rc = right::Constant::Number(y);
                let l = left::Comparison {
                    fact,
                    op,
                    constant: lc.clone(),
                };
                let r = right::Comparison {
                    fact,
                    op,
                    constant: rc.clone(),
                };
                assert_eq!(l.holds(&v), r.holds(&w), "comparison {x:?} {op:?} {y:?}");
                let l = left::Media {
                    query: String::new(),
                    fact,
                    op,
                    constant: lc,
                };
                let r = right::Media {
                    query: String::new(),
                    fact,
                    op,
                    constant: rc,
                };
                assert_eq!(l.holds(&v), r.holds(&w), "media {x:?} {op:?} {y:?}");
            }
        }
        count += 1;
    }
    println!("floating inputs per parameter {count}");
}
