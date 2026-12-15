use crate::{
    Asm, PlanBuilder, emit,
    kh::activation::wake,
    pack::{self, Wire},
};
use exact_plan::{EventKind, Opcode as O, TypeKind as T};
use exact_plan_analysis::{viewport::FIELDS, viewport_reads::Constant as C};
fn record(b: &PlanBuilder) {
    let p = b.plan();
    let mut expected = Wire::default();
    match wake(p) {
        None => expected.0.push(0),
        Some(rows) => {
            expected.0.push(1);
            for r in &rows {
                expected
                    .0
                    .push(FIELDS.iter().position(|&s| s == r.fact).unwrap() as u8);
                expected.0.push(r.op as u8);
                match &r.constant {
                    C::Number(x) => {
                        expected.0.push(0);
                        expected.blob(&x.to_le_bytes());
                    }
                    C::Bool(v) => {
                        expected.0.push(1);
                        expected.blob(&[*v as u8]);
                    }
                    C::Str(s) => {
                        expected.0.push(2);
                        expected.blob(s.as_bytes());
                    }
                }
                expected.blob(r.query.as_bytes());
            }
        }
    };
    emit("wake", &pack::wake(p), 0, &expected.0)
}
pub fn all() {
    let new = || PlanBuilder::new(exact_kernel_style::SCHEMA_DIGEST, 1);
    record(&new());
    let make = |name: &str| {
        let mut b = new();
        let n = b.primitive(T::Number);
        let t = b.record("Viewport", &[(name, n)]);
        let id = b.resource("v", "exactViewport", &[], t, None);
        (b, id, n)
    };
    for name in [
        "width",
        "height",
        "prefersReducedMotion",
        "prefersReducedTransparency",
        "prefersColorScheme",
        "prefersContrast",
        "displayMode",
        "hover",
        "pointer",
        "accessibilityTextSize",
        "segments",
        "bad",
    ] {
        for op in [O::Eq, O::Ne, O::Lt] {
            let (mut b, id, _) = make(name);
            let mut a = Asm::new();
            a.load_resource(id).field(0);
            match name {
                "width" | "height" => a.number(42.25),
                "prefersReducedMotion" => a.bool(false),
                "prefersReducedTransparency" => a.bool(true),
                "prefersColorScheme" => a.str(b.str("light")),
                "prefersContrast" => a.str(b.str("more")),
                "displayMode" => a.str(b.str("browser")),
                "hover" => a.str(b.str("none")),
                "pointer" => a.str(b.str("fine")),
                _ => a.number(7.),
            };
            a.simple(op);
            let c = b.code(a);
            b.action("a", &[], &[], c);
            record(&b);
        }
    }
    for i in 0..12 {
        let (mut b, id, num) = make("width");
        let mut a = Asm::new();
        a.load_resource(id);
        if i != 0 {
            a.field(0);
        }
        match i {
            2 => {
                a.number(1.).simple(O::Add);
            }
            3 => {
                a.bind_local()
                    .number(640.)
                    .load_local(0)
                    .simple(O::Le)
                    .drop_local();
            }
            4 | 5 => {
                let c = b.code(a);
                let d = b.derive("d", num, c);
                a = Asm::new();
                if i == 4 {
                    a.load_derive(d).number(12.).simple(O::Gt);
                }
            }
            6 => {
                let c = b.code(a);
                a = Asm::new();
                a.load_param(0).number(8.).simple(O::Ge);
                let code = b.code(a);
                let act = b.action("a", &[("arg", num)], &[], code);
                b.node(
                    0,
                    None,
                    None,
                    0,
                    &[],
                    &[(EventKind::Press, act, &[c])],
                    None,
                );
                record(&b);
                continue;
            }
            7 => {
                let l = a.label();
                a.jump(l);
                a.place(l).number(1.).simple(O::Eq);
            }
            8 => {
                a.str(b.str("dark")).simple(O::Eq);
            }
            9 => {
                a.number(1.)
                    .simple(O::Eq)
                    .load_resource(id)
                    .field(0)
                    .number(1.)
                    .simple(O::Eq);
            }
            10 => {
                a.number(1.)
                    .simple(O::Eq)
                    .load_resource(id)
                    .field(0)
                    .number(2.)
                    .simple(O::Ne);
            }
            11 => {
                a.bind_local().number(640.).load_local(0).simple(O::Gt);
            }
            _ => {}
        }
        let c = b.code(a);
        b.action("a", &[], &[], c);
        record(&b);
    }
}
