use crate::{other_refinements as port, refinements as stock, Ty, Types};
use contract_syntax::ast::vnext::{RefinementKind, RefinementTarget, ScalarRefinement};
use contract_syntax::{BinOp, Expr, SourceDecl, Span, TypeExpr};

fn bytes(seed: u64, i: u32) -> Vec<u8> {
    let mut v = vec![];
    // Enumerate every tag at the root and in a list. Also exercise a
    // maximal advertised length without allocating that many bytes.
    if i < 256 {
        return vec![i as u8];
    }
    if i < 512 {
        return vec![6, 1, 0, 0, 0, i as u8];
    }
    if i < 768 {
        return vec![i as u8, 255, 255, 255, 255];
    }
    match i % 16 {
        0 => {
            v.push(0);
            v.extend(seed.to_le_bytes())
        }
        1 => {
            v.push(2);
            v.extend(8u32.to_le_bytes());
            v.extend(seed.to_le_bytes())
        }
        2 => {
            v.push(2);
            v.extend(16u32.to_le_bytes());
            v.extend(format!("{seed:016x}").as_bytes())
        }
        3 => {
            v.push(6);
            v.extend(1u32.to_le_bytes());
            v.push(0);
            v.extend(seed.to_le_bytes())
        }
        4 => {
            v.push(6);
            v.extend(1u32.to_le_bytes());
            v.extend(vec![5; (seed % 67) as usize]);
            v.push(1);
            v.push(seed as u8)
        }
        5 => {
            v.push(7);
            v.extend(1u32.to_le_bytes());
            v.push(2);
            v.extend((seed as u32 % 10).to_le_bytes());
            v.extend(seed.to_le_bytes())
        }
        6 => {
            v.push(6);
            v.extend((seed as u32 % 10).to_le_bytes());
            v.extend(seed.to_le_bytes())
        }
        7 => {
            v.push(6);
            v.extend((seed as u32 % 512).to_le_bytes());
            v.resize(5 + (seed as usize % 512), 4)
        }
        _ => {
            v.push((i % 16 - 8) as u8);
            v.extend(seed.to_le_bytes());
            v.truncate((seed as usize >> 7) % 10)
        }
    }
    v
}
pub fn run() {
    use BinOp::*;
    let mut f = contract_syntax::parse(
        "fn id(x: number) -> number:\n  x\ncomponent App:\n  view:\n    text(\"ok\")\n",
    )
    .unwrap();
    let mut types = Types::default();
    let shapes = &mut types.shapes;
    let s = Span::at(1, 1, 1, 1);
    shapes
        .fns
        .insert("id".into(), (vec![Ty::Number], Ty::Number));
    f.sources.push(SourceDecl {
        name: "test".into(),
        shape: TypeExpr::Named("R".into(), s),
        params: vec![],
        profile: Default::default(),
        lines: vec![],
        span: s,
    });
    let x = Expr::Ident("x".into(), s);
    let mut state = 0x681e_923a_e34d_7291u64;
    let mut passed = 0u32;
    for i in 0..1_000_000u32 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let seed = state ^ (state >> 29);
        let key = match i % 11 {
            0 => "length".into(),
            1 => "🦎".into(),
            2 => "".into(),
            3 => "r".repeat(300),
            4 => "p\0q".into(),
            _ => format!("f{:x}", seed >> 16),
        };
        types.shapes.static_data.insert(
            "value".into(),
            (
                if i % 3 == 0 { Ty::String } else { Ty::Number },
                bytes(seed, i).into(),
            ),
        );
        let elem = match i % 4 {
            0 => Ty::Number,
            1 => Ty::Record("R".into()),
            2 => Ty::List(Box::new(Ty::Record("S".into()))),
            _ => Ty::Option(Box::new(Ty::Record("S".into()))),
        };
        types.shapes.map.insert(
            "R".into(),
            vec![(key.clone(), Ty::Number), ("link".into(), elem)],
        );
        let field = |name: &str| ScalarRefinement {
            target: RefinementTarget::ShapeField {
                shape: name.into(),
                field: key.clone(),
            },
            kind: RefinementKind::Range {
                min: -((seed % 17) as f64),
                max: ((seed >> 36) % 13) as f64,
            },
            span: s,
        };
        let mut rs = vec![field("R"), field("S")];
        if i % 5 == 0 {
            let mut replacement = field("R");
            replacement.kind = RefinementKind::Range { min: 7., max: 7. };
            rs.push(replacement);
        }
        let n = Expr::Number(
            match i % 6 {
                0 => 0.,
                1 => -0.,
                2 => 1.,
                3 => f64::from_bits(seed),
                _ => ((seed >> 24) % 1024) as f64 / 8. - 64.,
            },
            s,
        );
        let (a, b) = if seed & 1 != 0 {
            (x.clone(), n.clone())
        } else {
            (n.clone(), x.clone())
        };
        let cmp = Expr::Binary(
            [Lt, Le, Gt, Ge, Eq, Ne][(seed % 6) as usize],
            Box::new(a.clone()),
            Box::new(b.clone()),
            s,
        );
        let calc = Expr::Binary(
            [Add, Sub, Mul, Div, Rem][(i % 5) as usize],
            Box::new(a),
            Box::new(b),
            s,
        );
        let arg = Expr::NamedArg(key.clone(), Box::new(calc.clone()), s);
        let fields = if i % 3 == 0 {
            vec![arg.clone(), arg.clone()]
        } else {
            vec![arg.clone()]
        };
        let member = Expr::Member(
            Box::new(Expr::RecordUpdate {
                base: Box::new(x.clone()),
                fields,
                span: s,
            }),
            key,
            s,
        );
        let call = Expr::Call("R".into(), vec![if i % 2 == 0 { arg } else { n }], s);
        let a = stock::generated_probe(&f, &types, &rs, seed, &cmp, &calc, &member, &call);
        let b = port::generated_probe(&f, &types, &rs, seed, &cmp, &calc, &member, &call);
        assert_eq!(a, b, "iteration {i} state {seed}");
        let missing = crate::fa::k::missing();
        assert!(missing.is_empty(), "{missing:?} iteration {i}");
        passed += 1;
    }
    println!("{passed}")
}
