// Differential for the one bytecode reader owned by display. Direct and
// nested expressions share a valid string pool, even when code is truncated.
#[path = "adapter/display_bridge.rs"]
mod display_bridge;
#[path = "adapter/tier2.rs"]
mod k;
use exact_core_plan as reference;
use exact_plan::{BindingKind, BindingsRange, BindingsRow, Code, NodesRow, Opcode, Operand, Plan};
use std::collections::BTreeSet;

fn draw(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    seed.rotate_right(16)
}

fn expression(p: &mut Plan, seed: &mut u32, tag: u8) -> Code {
    let code = p.code.to_mut();
    let offset = code.len();
    let depth = draw(seed) % 6;
    for i in 0..depth {
        let byte = if i == 0 { tag } else { draw(seed) as u8 };
        code.push(byte);
        if let Some(op) = Opcode::from_wire(byte) {
            for operand in op.operands() {
                let n = draw(seed);
                match operand {
                    Operand::U8 | Operand::Enum(_) => code.push(n as u8),
                    Operand::U16 => code.extend((n as u16).to_le_bytes()),
                    Operand::Str => code.extend((n % 8).to_le_bytes()),
                    Operand::Idx(_) | Operand::U32 => code.extend(n.to_le_bytes()),
                    Operand::F64 => code.extend((n as f64).to_le_bytes()),
                }
            }
        }
    }
    code.push(Opcode::Str as u8);
    code.extend((draw(seed) % 8).to_le_bytes());
    code.push(Opcode::Return as u8);
    if draw(seed) % 5 == 0 {
        let cut = draw(seed) as usize % (code.len() - offset + 1);
        code.truncate(offset + cut);
    }
    Code {
        offset: offset as u32,
        len: (code.len() - offset) as u32,
    }
}

fn compare(i: u32, seed: &mut u32) {
    let mut p = Plan::default();
    for s in [
        "inline", "anywhere", "auto", "justify", "", "\0", "🦀\r\n", "inline ",
    ] {
        p.strings.push(s);
    }
    let ids = [6, 13, 43, 46, 68, 87, 92, 93, 94, 204, 67, 65535];
    for id in [31, ids[draw(seed) as usize % ids.len()], 68] {
        let expr = expression(&mut p, seed, i as u8);
        let kind = if draw(seed) % 8 == 0 {
            BindingKind::Prop
        } else {
            BindingKind::Style
        };
        p.bindings.to_mut().push(BindingsRow {
            kind,
            id,
            expr,
            written: true,
        });
    }
    p.nodes.to_mut().push(NodesRow {
        node_type: (draw(seed) % 8) as u8,
        parent: None,
        arm: None,
        order: 0,
        handlers: Default::default(),
        surface: None,
        bindings: BindingsRange { start: 0, len: 3 },
    });
    let mut skip = BTreeSet::new();
    if draw(seed) % 7 == 0 {
        skip.insert(0);
    }
    let want = reference::tier2_text_promotions(&p, &skip);
    let got = k::tier2_text_promotions(&p, &skip);
    let same = want
        .iter()
        .map(|x| (x.node, x.property, x.reason))
        .eq(got.iter().map(|x| (x.node, x.property, x.reason)));
    if !same
        || reference::needs_tier2_text(&p) != k::needs_tier2_text(&p)
        || reference::format_tier2_promotion_diagnostic(&want)
            != k::format_tier2_promotion_diagnostic(&got)
    {
        let input = display_bridge::Query::tier2(&p, &skip);
        panic!(
            "case {i}, words {:?}, pool {:?}, expected {want:?}, got {got:?}",
            input.a, input.text
        );
    }
    let mut raw = "a\0Ω\n🦀".as_bytes().to_vec();
    raw.extend(draw(seed).to_le_bytes());
    raw.truncate(draw(seed) as usize % (raw.len() + 1));
    let expected = match std::str::from_utf8(&raw) {
        Ok(_) => raw.len() as u64,
        Err(e) => e.valid_up_to() as u64 | ((e.error_len().unwrap_or(0) as u64) << 32),
    };
    assert_eq!(
        display_bridge::ffi::base_validate(&raw).unwrap(),
        expected,
        "case {i} bytes {raw:?}"
    );
}

fn main() {
    if let Some(mode) = std::env::args().nth(1) {
        let ok = match mode.as_str() {
            "carried" => k::tier2_carried_style(204) == reference::tier2_carried_style(204),
            "query" => {
                k::format_tier2_promotion_diagnostic(&[])
                    == reference::format_tier2_promotion_diagnostic(&[])
            }
            _ => panic!("unknown probe"),
        };
        println!("{}/1 passed", u8::from(ok));
        std::process::exit(i32::from(!ok));
    }
    let mut seed = 0x1709;
    let mut n = 0;
    for i in 0..1_000_000 {
        compare(i, &mut seed);
        n += 1;
    }
    println!("{n}/{n} passed");
}
