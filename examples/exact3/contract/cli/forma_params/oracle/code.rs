use exact_plan::{Opcode, Operand, Plan};
use std::io::Write;
include!("reference_reads.rs");

fn emit(plan: &Plan, code: &[u8], f: &mut std::fs::File) {
    let mut words = Vec::new();
    let r = reads(plan, code);
    for (slot, rd) in std::iter::once((None, &r)).chain(r.stores.iter().map(|(s, r)| (Some(*s), r)))
    {
        if let Some(slot) = slot {
            words.extend([34, slot as u32])
        }
        for s in &rd.strings {
            words.extend([2, plan.strings.iter().position(|t| t == *s).unwrap() as u32])
        }
        for &s in &rd.slots {
            words.extend([6, s as u32])
        }
        for &d in &rd.derives {
            words.extend([7, d as u32])
        }
    }
    let raw: String = plan
        .read_code(code)
        .0
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let expected: String = words
        .iter()
        .flat_map(|w| w.to_le_bytes())
        .map(|b| format!("{b:02x}"))
        .collect();
    writeln!(f, "{}\t{}\t={}", plan.strings.len(), raw, expected).unwrap()
}

pub fn capture() {
    let p = contract::compile("component App\n  view\n    text \"x\" color=\"#112233\"\n").unwrap();
    let mut f = std::fs::File::create("code.tsv").unwrap();
    for b in p.bindings.iter() {
        emit(&p, p.code(b.expr), &mut f)
    }
    let mut seed = 29921u32;
    let mut op = |n: u8| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut code = vec![n];
        for x in Opcode::from_wire(n).unwrap().operands() {
            match x {
                Operand::U8 | Operand::Enum(_) => code.push(0),
                Operand::U16 => code.extend_from_slice(&0u16.to_le_bytes()),
                Operand::F64 => code.extend_from_slice(&0f64.to_le_bytes()),
                Operand::Str => {
                    code.extend_from_slice(&(seed % p.strings.len() as u32).to_le_bytes())
                }
                _ => code.extend_from_slice(&seed.to_le_bytes()),
            }
        }
        code
    };
    for n in 0..=60 {
        let one = op(n);
        let mut bytes = op(2);
        bytes.extend(op(6));
        bytes.extend(&one);
        bytes.extend(op(21));
        emit(&p, &bytes, &mut f);
        if one.len() > 1 {
            emit(&p, &one[..one.len() - 1], &mut f)
        }
    }
    for seq in [
        &[2, 37, 38, 6, 28, 34, 38, 34, 39][..],
        &[2, 37, 38, 34, 38, 7, 21, 39],
        &[6, 7, 28, 37, 38, 38, 15, 34, 39],
        &[2, 7, 37, 38, 6, 34, 34, 39],
    ] {
        let bytes: Vec<_> = seq.iter().flat_map(|&o| op(o)).collect();
        emit(&p, &bytes, &mut f)
    }
    emit(&p, &[2, 0, 0, 0, 0, 255], &mut f);
    emit(&p, &[2, 255, 255, 255, 255, 34, 0, 0, 0, 0], &mut f);
    let mut random = 99u32;
    for _ in 0..128 {
        let mut bytes = Vec::new();
        for _ in 0..32 {
            random = random.wrapping_mul(1664525).wrapping_add(1013904223);
            let ops = [2, 6, 7, 34, 36, 37, 38, 39, 21, 17, 15, 28, 29, 35, 41, 27];
            bytes.extend(op(ops[(random >> 28) as usize]))
        }
        emit(&p, &bytes, &mut f)
    }
}
