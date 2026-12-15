use crate::{P, emit, kh::bridge::*, pack::Wire};
use exact_kernel_style::PropValue as R;
use exact_plan::Value as V;
fn case(id: u16, v: V) {
    let mut w = Wire::default();
    w.value(&v);
    w.0.splice(0..0, u32::from(id).to_le_bytes());
    let mut expected = vec![];
    let (tag, n) = match prop_value(id, &v) {
        Err(BridgeError::UnknownProp(i)) => {
            assert_eq!(i, id);
            (1, 0)
        }
        Err(BridgeError::PropKind { prop, value }) => {
            assert_eq!(prop as u16, id);
            let mut inner = &v;
            let mut pos = 0;
            while let V::Option(Some(x)) = inner {
                if inner == &value {
                    break;
                }
                inner = x;
                pos += 8;
            }
            (2, pos)
        }
        Err(BridgeError::Unset(_)) => (3, 0),
        Ok((p, r)) => {
            assert_eq!(id, p as u16);
            match r {
                R::Str(s) => {
                    expected = s.as_str().as_bytes().into();
                    (4, expected.len() as u64)
                }
                R::Bool(b) => (5, b as u64),
                R::Int(i) => {
                    expected = i.to_le_bytes().into();
                    (6, 8)
                }
                R::Float(f) => {
                    let canonical=if f.is_nan() { f64::from_bits(0x7ff8_0000_0000_0000) } else { f };
                    expected = canonical.to_le_bytes().into();
                    (7, 8)
                }
            }
        }
        _ => unreachable!(),
    };
    emit("prop", &w.0, (tag << 32) | n, &expected)
}
pub fn all() {
    use P::*;
    for (p, words) in [
        (Wakelock, &["screen", "none", "wake"][..]),
        (
            Orientationlock,
            &[
                "portrait",
                "landscape",
                "portrait-primary",
                "portrait-secondary",
                "landscape-primary",
                "landscape-secondary",
                "natural",
                "any",
                "current",
                "none",
                "auto",
                "Portrait",
            ],
        ),
        (BackgroundMaterial, &["none", "blur"]),
        (
            TextX,
            &["", " , ", "12pt 30%,-.4in,3e2", "34 5em", "2cm,", "1e60"],
        ),
        (
            RefX,
            &[" top ", "left", "right", " center ", "2.0 px", "1.2PC"],
        ),
        (RefY, &["left", "top", "bottom", "center"]),
        (
            Fx,
            &[
                "1mm", "1x", "5%", "1e-4", "1in", "NaN", "3px,4px", "1ex", "",
            ],
        ),
        (Popover, &["manual", "auto"]),
    ] {
        for s in words {
            case(p as u16, V::str(s));
        }
    }
    case(65535, V::Unit);
    case(18, V::Bool(false));
    for n in [
        0.,
        -0.,
        -2.,
        1.5,
        12.,
        1e-9,
        1e21,
        1e22,
        1e40,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        -9223372036854775808.,
        9223372036854775808.,
    ] {
        for p in [Text, HeadStatus, Volume] {
            case(p as u16, V::Number(n));
        }
    }
    for (p, v) in [
        (Checked, V::Bool(true)),
        (Checked, V::Number(1.)),
        (Wakelock, V::Number(0.)),
        (Popover, V::some(V::some(V::str("hi")))),
        (Popover, V::some(V::Bool(false))),
        (Popover, V::Option(None)),
        (KeepMounted, V::Unit),
        (AtomFaces, V::Unit),
        (Decorations, V::Unit),
        (AtomFaces, V::list(vec![])),
        (Decorations, V::record(vec![V::str("x"), V::list(vec![])])),
    ] {
        case(p as u16, v);
    }
    for items in [
        vec![V::Bool(true); 64],
        vec![V::Bool(false); 65],
        vec![V::Unit],
        vec![V::some(V::some(V::Bool(true)))],
        vec![V::Number(f64::NAN)],
        vec![
            V::Option(None),
            V::some(V::str("hi\n\u{8}\u{c}")),
            V::Bool(false),
            V::Number(0.25),
            V::Number(-0.),
            V::Number(1e-7),
        ],
    ] {
        case(KeepMounted as u16, V::list(items))
    }
}
