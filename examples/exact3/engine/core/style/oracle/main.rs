extern crate alloc;
use exact_core::{style_ir::*, CoreFault};
use StylePropId as P;
use StyleValue as V;
mod values;
use values::{value, words};
fn save(key: &str, data: Vec<u32>) {
    let raw: Vec<_> = data.into_iter().flat_map(u32::to_le_bytes).collect();
    std::fs::write(format!("{key}.bin"), raw).unwrap();
}
fn rule(p: u16, v: V) -> StyleRule {
    StyleRule {
        property: P(p),
        operand: StyleOperand::Value(v),
        selector: Selector::default(),
        specificity: 1,
        order: 0,
    }
}
fn candidates() -> Vec<V> {
    let mut list = vec![
        V::Length(-1),
        V::Length(0),
        V::Length(9),
        V::Percent(-32),
        V::Auto,
        V::Color(u32::MAX),
        V::ColorPair([0x801122ff, 0xaabbccdd]),
        V::Calc(CalcExpr {
            length: -32,
            basis_points: 2500,
        }),
        V::HeadingWeight,
        V::Hairline,
        V::ControllerMargin(1),
        V::ControllerMargin(-1),
        V::ControllerMargin(0),
    ];
    for (tag, n) in [(5, 4), (6, 2), (7, 7), (8, 2)] {
        for i in 0..n {
            list.push(value([tag, i, 0, 0]));
        }
    }
    for i in (0..=17).chain([63, 64, 700, 1000, 1001, 65535]) {
        list.push(V::Keyword(i));
    }
    for i in [0, 1, 3, 4, 6, 7, 10, 11, 255] {
        list.extend([
            V::LengthRamp(i),
            V::ColorRole(i),
            V::Inset(InsetLength {
                edge: i,
                adjustment: -17,
            }),
            V::NamedFont(i.into()),
            V::CappedFont(i.into(), 12f32.to_bits()),
        ]);
    }
    for i in [
        0,
        1,
        0x80000000,
        0x80000001,
        0x3f800000,
        0x3f800001,
        0x7f7fffff,
        0x7f800000,
        0xff800000,
        0x7fa00031,
        u32::MAX,
    ] {
        list.extend([
            V::Factor(i),
            V::Points(i),
            V::Rem(i),
            V::Em(i),
            V::CappedFont(1, i),
            V::Ratio([i, 0]),
            V::AutoRatio([0, i]),
        ]);
    }
    for i in [
        0,
        1,
        0x40000000,
        0x40000001,
        0x4000ffff,
        0x80000000,
        0x80000001,
        0xc0000001,
        u32::MAX,
    ] {
        list.extend([
            V::GridPlacement([i, 0]),
            V::GridPlacement([0, i]),
            V::Integer(i),
            V::Math(i),
            V::GridColumns(i),
        ]);
    }
    for i in [0, 1, 7, 65535] {
        for px in [
            0f64,
            -17.375,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NAN,
            f64::MAX,
        ] {
            list.push(V::MathPx(i, px.to_le_bytes()));
        }
    }
    list
}
fn code<T>(result: Result<T, CoreFault>) -> u32 {
    match result {
        Ok(_) => 0,
        Err(CoreFault::MalformedStyle) => 15,
        Err(CoreFault::BudgetExceeded) => 19,
        Err(CoreFault::OutOfBounds) => 10,
        Err(CoreFault::IntegerOverflow) => 16,
        Err(e) => panic!("{e:?}"),
    }
}
fn matrix() {
    let mut data = vec![];
    for v in candidates() {
        let mut bits = [0u32; 3];
        assert_eq!(v, value(words(v)));
        data.extend(words(v));
        data.extend([
            v.edge_scalar().is_some() as u32,
            v.edge_scalar().unwrap_or_default(),
        ]);
        for (i, p) in (0..=88).chain([0x7fff, 0x8000, 0x8001, 0xffff]).enumerate() {
            if StyleIr::compile(&[rule(p, v)]).is_ok() {
                bits[i / 32] |= 1 << (i % 32);
            }
        }
        data.extend(bits);
    }
    save("matrix", data);
}
fn lengths() {
    let mut data = vec![];
    let mut cases = candidates();
    let mut seed = 607u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed as i32
    };
    for _ in 0..90 {
        cases.push(V::Calc(CalcExpr {
            length: next(),
            basis_points: next(),
        }));
    }
    for v in cases {
        if !matches!(
            v,
            V::Length(_) | V::Points(_) | V::Percent(_) | V::Calc(_) | V::Auto | V::Hairline
        ) {
            continue;
        }
        for basis in [i32::MIN, -700, 0, 1024, i32::MAX, next()] {
            let result = v.length(basis);
            data.extend(words(v));
            let x = result.as_ref().ok().copied().flatten();
            data.extend([
                basis as u32,
                code(result),
                x.is_some() as u32,
                x.unwrap_or_default() as u32,
            ]);
        }
    }
    save("units", data);
}
#[path = "admitted.rs"]
mod samples;
mod tokens;
mod wire;
fn main() {
    matrix();
    samples::collect();
    wire::collect();
    tokens::collect();
    lengths();
}
