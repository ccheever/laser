use exact_core::{
    layout_seam::{Constraints, LayoutKind},
    style_ir::StyleIr,
    vm::*,
    CoreFault as F, SlotId,
};
mod k {
    include!("native/unit.rs");
}
mod interim_plan;
use interim_plan::INTERIM_TEXT_PLAN;
include!("program.rs");
fn draw(state: &mut u32) -> usize {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    *state as usize
}
fn code(e: F) -> u32 {
    match e {
        F::DivByZero => 1,
        F::StepBudgetExceeded => 4,
        F::DepthBudgetExceeded => 5,
        F::InvalidOpcode => 6,
        F::UnsupportedOpcode => 7,
        F::TypeMismatch => 8,
        F::StackUnderflow => 9,
        F::OutOfBounds => 10,
        F::AllocationRefused => 11,
        F::InvalidPlan => 13,
        F::MalformedRecord => 14,
        F::MalformedStyle => 15,
        F::IntegerOverflow => 16,
        _ => panic!("{e:?}"),
    }
}
fn compare(bytes: &[u8], arithmetic: bool, case: usize) -> bool {
    let table = if arithmetic {
        arithmetic_opcode_table()
    } else {
        text_opcode_table()
    };
    let plan = PlanLoader::load(bytes, &table);
    let mut words = [0; 512];
    let actual = k::core_vm_load(bytes, arithmetic, &mut words).unwrap();
    let expected = plan.as_ref().err().map_or(0, |e| code(*e));
    assert_eq!(actual, expected, "plan {case} {bytes:?}");
    let Ok(plan) = plan else { return false };
    let budget = VmBudget {
        steps: (case % 31) as u32,
        stack: case % 7,
        depth: case % 5,
    };
    let mut emitted = Vec::new();
    let mut callback = |s: &str| {
        emitted.push(s.to_string());
        Ok(SlotId::initial(0))
    };
    let want = plan
        .execute(&table, budget, &mut callback)
        .map(|v| match v {
            None => (0, 0, None),
            Some(Value::Text(s)) => (1, 0, Some(s.to_string())),
            Some(Value::Int(n)) => (2, n as u64, None),
        })
        .map_err(code);
    let mut state = [0, budget.steps, 0, 0, 0];
    let mut stack = [0; 16];
    let mut calls = [0; 6];
    let mut output = Vec::new();
    let text = |i: u64| {
        let p = 4 + i as usize * 3;
        let start = words[p + 1] as usize;
        core::str::from_utf8(&bytes[start..start + words[p + 2] as usize])
            .unwrap()
            .to_string()
    };
    let got = loop {
        let status = k::core_vm_continue(
            &bytes[words[1] as usize..words[2] as usize],
            words[1] - words[0],
            &words[4..4 + words[3] as usize * 3],
            arithmetic,
            budget.stack as u64,
            budget.depth as u64,
            &mut state,
            &mut stack,
            &mut calls,
        )
        .unwrap();
        let top = state[2] as usize * 2;
        if status == 35 {
            output.push(text(stack[top + 1]));
            continue;
        }
        if status != 0 {
            break Err(status);
        }
        if top == 0 {
            break Ok((0, 0, None));
        }
        let value = stack[top - 1];
        if stack[top - 2] == 1 {
            break Ok((1, 0, Some(text(value))));
        }
        break Ok((2, value, None));
    };
    assert_eq!(want, got, "run {case} {bytes:?}");
    assert_eq!(emitted, output, "emit {case} {bytes:?}");
    true
}
// A second independent stream keeps plan generation reproducible.
fn text_stream(seed: u32, count: usize) -> usize {
    let mut rng = seed;
    let mut checked = 0;
    for case in 0..count {
        let mut input = String::new();
        let mut rust = exact_core::layout_seam::Collapsed::default();
        let mut state = [0u64; 3];
        let parts = 1 + draw(&mut rng) % 5;
        for _ in 0..parts {
            let at = input.len();
            for _ in 0..draw(&mut rng) % 12 {
                let c = match draw(&mut rng) % 12 {
                    0 => ' ',
                    1 => '\r',
                    2 => '\n',
                    3 => '\t',
                    4 => '\0',
                    5 => '\u{b}',
                    6 => '\u{a0}',
                    7 => '\u{3000}',
                    8 => '\u{10ffff}',
                    _ => char::from_u32((draw(&mut rng) % 0x110000) as u32).unwrap_or('\u{fffd}'),
                };
                input.push(c);
            }
            rust.push(&input[at..]);
            assert_eq!(
                k::core_collapse(input[at..].as_bytes(), &mut state).unwrap(),
                0,
                "collapse {case} {input:?}"
            );
            let n = k::core_collapsed_length(state[0], state[1]).unwrap();
            assert_eq!(rust.length() as u64, n, "length {case} {input:?} {state:?}");
        }
        checked += 1;
    }
    checked
}
fn main() {
    let seed = 0x9b761845u32;
    let mut rng = seed;
    let mut corpus = vec![INTERIM_TEXT_PLAN.to_vec()];
    let style = StyleIr::compile(&[]).unwrap();
    for kind in LayoutKind::ALL {
        let node = |kind, parent| LayoutDescriptor {
            kind,
            parent,
            style: &style,
            space: Constraints::new(0, i32::MAX),
        };
        corpus.push(
            compile_text_layout(
                &["", "é\0🕊"],
                &[0, 1],
                &[node(LayoutKind::Container, None), node(kind, Some(0))],
            )
            .unwrap(),
        );
    }
    let mut accepted = [0usize; 2];
    let count = 1048576;
    for i in 0..count {
        let mut bytes = if i % 3 == 0 {
            let mut steps = Vec::new();
            for _ in 0..draw(&mut rng) % 10 {
                let op = if i % 17 == 0 {
                    i as u8
                } else {
                    (draw(&mut rng) % 5) as u8
                };
                let arg = match op {
                    0 => draw(&mut rng) % 4,
                    3 => draw(&mut rng) % 8,
                    _ => 0,
                };
                steps.push((op, arg as u32));
            }
            let mut raw = program(&steps);
            raw[37..45].copy_from_slice(&(draw(&mut rng) as i32 as i64).to_le_bytes());
            raw[46..54].copy_from_slice(&((draw(&mut rng) % 5) as i64 - 2).to_le_bytes());
            raw
        } else {
            corpus[draw(&mut rng) % corpus.len()].clone()
        };
        let pos = draw(&mut rng) % bytes.len();
        match draw(&mut rng) % 10 {
            0 => bytes.truncate(pos),
            1 => bytes.push(i as u8),
            2 => {
                let p = pos.min(bytes.len() - 4);
                bytes[p..p + 4].copy_from_slice(&u32::MAX.to_le_bytes());
            }
            3 => bytes[pos] ^= 1 << (draw(&mut rng) % 8),
            4 => bytes[pos] = i as u8,
            5 => bytes[25] = 0xff,
            6 => {
                bytes.remove(pos);
            }
            _ => (),
        }
        for j in 0..2 {
            accepted[j] += compare(&bytes, j == 1, i) as usize;
        }
    }
    let text = text_stream(seed ^ 0xc7d2ab1e, count);
    println!("{{\"inputs_per_table\":{count},\"streams\":{text},\"accepted\":{accepted:?},\"seed\":{seed}}}");
}
