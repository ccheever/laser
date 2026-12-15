// Feed only plan-assembler expressions to the validated binding reader.
use exact_plan::{asm::Asm, StrId};
mod laser {
    include!(env!("CE_PAINT_RS"));
}

fn main() {
    let source = include_str!(concat!(
        env!("RUST_TREE"),
        "/engine/core-engine/tests/fixtures/opacity-label.contract"
    ));
    let mut plan = contract::compile(source).unwrap();
    assert!(plan.strings.len() > 0, "the label fixture must provide string literals");
    let mut b = plan.binding(exact_plan::BindingsId(0));
    let mut state = 0x7a0149c9_u64;
    let mut totals = [0usize; 3];
    let mut loan = [0u8; 12];
    loan[..4].copy_from_slice(&0x10030u32.to_le_bytes());
    for i in 0..1_000_000 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut code = Asm::new();
        let id = (state >> 32) as u32 % plan.strings.len() as u32;
        match state % 5 {
            0 => code.number(f64::from_bits(state)),
            1 => code.bool(state & 0x100 != 0),
            2 => code.str(StrId(id)),
            3 => code.str(StrId(id)).list(1),
            _ => {
                let n = (state >> 8) as u32 % 8;
                for k in 0..n {
                    code.number(f64::from(k));
                }
                code.list(n)
            }
        };
        let code = code.finish();
        let offset = (state >> 16) as u32 % 17;
        let pool = plan.code.to_mut();
        pool.clear();
        pool.resize(offset as usize, 0xff);
        pool.extend(&code);
        pool.push(0xff);
        b.expr.offset = offset;
        b.expr.len = code.len() as u32;
        let literal = exact_core_plan::literal_value(&plan, &b);
        let string = literal.as_ref().and_then(|v| v.as_str());
        let expected = if let Some(text) = string {
            assert_eq!(text, plan.str(StrId(id)));
            u64::from(id) + 1
        } else {
            0
        };
        loan[4..8].copy_from_slice(&offset.to_le_bytes());
        loan[8..].copy_from_slice(&b.expr.len.to_le_bytes());
        let dynamic = literal.is_none();
        let found = laser::ce_literal_id(true, 47, &code).unwrap();
        let effect = laser::ce_can_change(0, true, 48, &code).unwrap();
        let row = laser::ce_stack_bindings(0, &loan, &plan.code).unwrap();
        assert_eq!((found, effect, row), (expected, dynamic, u32::from(dynamic)),
                   "case {i} seed {state} code {code:?} binding {loan:?}");
        totals[if dynamic { 0 } else if string.is_some() { 1 } else { 2 }] += 1;
    }
    println!("{} {} {}", totals[0], totals[1], totals[2]);
}
