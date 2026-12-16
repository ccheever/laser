use exact_core::layout_seam::{form_control_size, native_button_size, LayoutKind};
fn kinds() {
    let mut bytes = Vec::new();
    let pack = |size: [i32; 2]| (size[0] as u64) | ((size[1] as u64) << 32);
    bytes.extend(pack(native_button_size()).to_le_bytes());
    for parent in LayoutKind::ALL {
        bytes.extend([
            parent as u8,
            parent.is_form_control() as u8,
            parent.is_top_layer() as u8,
            parent.is_text() as u8,
            parent.is_table_part() as u8,
            parent.is_leaf() as u8,
        ]);
        bytes.extend(
            form_control_size(parent)
                .map_or(u64::MAX, pack)
                .to_le_bytes(),
        );
        for child in LayoutKind::ALL {
            bytes.push(parent.accepts_child(child) as u8);
        }
    }
    std::fs::write("kinds.bin", bytes).unwrap();
}
fn main() {
    intern::collect();
    bindings::collect();
    admission::collect();
    refusal::collect();
    gaps::collect();
    box_style::collect();
    points::collect();
    environment::collect();
    environment::regions();
    plans();
    kinds();
}

mod interim_plan;
use interim_plan::INTERIM_TEXT_PLAN;
include!("program.rs");
use exact_core::{layout_seam::Constraints, style_ir::StyleIr, vm::*, CoreFault as F, SlotId};
fn error(e: F) -> u32 {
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
fn plan(
    data: &mut Vec<u8>,
    bytes: &[u8],
    arithmetic: bool,
    steps: u32,
    stack: usize,
    depth: usize,
) {
    let table = if arithmetic {
        arithmetic_opcode_table()
    } else {
        text_opcode_table()
    };
    let loaded = PlanLoader::load(bytes, &table);
    let mut tag = 0u32;
    let mut result = 0u64;
    let mut emitted = Vec::new();
    let mut exec = 0;
    let status = match loaded {
        Ok(p) => {
            let mut final_text = None;
            let mut emit = |text: &str| {
                emitted.push(text.to_string());
                Ok(SlotId::initial(7))
            };
            let v = p.execute(
                &table,
                VmBudget {
                    steps,
                    stack,
                    depth,
                },
                &mut emit,
            );
            match v {
                Err(e) => exec = error(e),
                Ok(Some(Value::Int(n))) => {
                    tag = 2;
                    result = n as u64;
                }
                Ok(Some(Value::Text(s))) => {
                    tag = 1;
                    result = s.len() as u64;
                    final_text = Some(s.to_string());
                }
                Ok(None) => (),
            }
            emitted.extend(final_text);
            0
        }
        Err(e) => error(e),
    };
    for x in [
        bytes.len() as u32,
        arithmetic as u32,
        steps,
        stack as u32,
        depth as u32,
        status,
        exec,
        tag,
        emitted.len() as u32,
    ] {
        data.extend(x.to_le_bytes());
    }
    data.extend(result.to_le_bytes());
    data.extend(bytes);
    for text in emitted {
        data.extend((text.len() as u32).to_le_bytes());
        data.extend(text.as_bytes());
    }
}
fn plans() {
    let mut data = Vec::new();
    plan(&mut data, INTERIM_TEXT_PLAN, false, 2, 1, 0);
    std::fs::write("interim.bin", &data).unwrap();
    data.clear();
    for n in 0..INTERIM_TEXT_PLAN.len() {
        plan(&mut data, &INTERIM_TEXT_PLAN[..n], false, 4, 3, 2);
    }
    for (at, b) in [
        (0, 0),
        (4, 2),
        (8, 255),
        (16, 9),
        (20, 0),
        (25, 255),
        (36, 9),
        (37, 255),
        (38, 1),
        (43, 1),
        (37, 2),
    ] {
        let mut bytes = INTERIM_TEXT_PLAN.to_vec();
        bytes[at] = b;
        plan(&mut data, &bytes, false, 4, 3, 2);
    }
    let mut trailing = INTERIM_TEXT_PLAN.to_vec();
    trailing.push(0);
    plan(&mut data, &trailing, false, 4, 3, 2);
    for op in 0..=255 {
        plan(&mut data, &program(&[(op, 0)]), true, 5, 4, 3);
    }
    std::fs::write("sections.bin", &data).unwrap();
    data.clear();
    for (tail, steps, depth, stack) in [
        (vec![(0, 1), (0, 2), (2, 0)], 30, 4, 4),
        (vec![(0, 1)], 2, 4, 4),
        (vec![(3, 2)], 30, 1, 4),
        (vec![(3, 2)], 3, 0, 4),
        (vec![(3, 3), (4, 0)], 5, 1, 4),
        (vec![(2, 0)], 30, 4, 4),
        (vec![(0, 1), (1, 0)], 30, 4, 4),
        (vec![(0, 1), (0, 2)], 30, 4, 1),
        (vec![(0, 0)], 30, 4, 1),
        (vec![(3, 3), (0, 1)], 30, 4, 4),
        (vec![(4, 0)], 30, 4, 4),
        (vec![(0, 0), (2, 0)], 30, 4, 4),
        (vec![(0, 1), (2, 0)], 30, 4, 4),
        (vec![(0, 0), (0, 1), (2, 0)], 30, 4, 4),
        (vec![(0, 1), (0, 1), (2, 0)], 30, 4, 4),
        (vec![(3, 0)], 7, 30, 4),
    ] {
        let mut ops = vec![(0, 0), (1, 0)];
        ops.extend(tail);
        plan(&mut data, &program(&ops), true, steps, stack, depth);
    }
    for a in [i64::MIN, -91, -1, 0, 1, 7, i64::MAX] {
        for b in [i64::MIN, -7, -1, 0, 1, 7, i64::MAX] {
            let mut raw = program(&[(0, 1), (0, 2), (2, 0)]);
            raw[37..45].copy_from_slice(&a.to_le_bytes());
            raw[46..54].copy_from_slice(&b.to_le_bytes());
            plan(&mut data, &raw, true, 3, 2, 1);
        }
    }
    std::fs::write("traps.bin", &data).unwrap();
    data.clear();
    let style = StyleIr::compile(&[]).unwrap();
    let desc = |kind, parent| LayoutDescriptor {
        kind,
        parent,
        space: Constraints::new(700, 300),
        style: &style,
    };
    let mut compiled = Vec::new();
    for kind in LayoutKind::ALL {
        let bytes = compile_text_layout(
            &["Hello world"],
            &[0, 0],
            &[desc(LayoutKind::Container, None), desc(kind, Some(0))],
        )
        .unwrap();
        compiled.extend(&bytes);
        plan(&mut data, &bytes, false, 4, 1, 0);
        if matches!(kind, LayoutKind::Text | LayoutKind::Image) {
            for n in 0..bytes.len() {
                let mut other = bytes.clone();
                other[n] ^= 255;
                plan(&mut data, &other, false, 4, 1, 0);
            }
        }
    }
    std::fs::write("descriptor.bin",&compiled[8*270..9*270]).unwrap();
    std::fs::write("compiled.bin", compiled).unwrap();
    std::fs::write("layouts.bin", &data).unwrap();
}
mod environment;
mod gaps;
mod box_style;
mod points;
mod refusal;
mod admission;
mod bindings;
mod intern;
