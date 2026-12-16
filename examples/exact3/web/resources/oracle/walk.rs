// Compare the actual bytecode iterator and generated ABI on every tag,
// including truncated operands, random mixtures and high slot indexes.
#[path = "webresources.rs"]
mod k;
use exact_plan::{bytecode::instructions, Opcode, Operand};
fn next(state: &mut u32) -> u32 {
    *state = state.wrapping_mul(1664525).wrapping_add(1013904223);
    *state
}
fn main() {
    let mut seed = 0xace55u32;
    let mut data = Vec::new();
    let mut want = Vec::new();
    let mut got = [0; 512];
    let mut refused = 0;
    let mut passed = 0;
    let mut controls = [false; 2];
    for i in 0..1_000_000 {
        data.clear();
        if i < 256 {
            data.push(i as u8);
        } else {
            for _ in 0..(next(&mut seed) >> 28) {
                let op = Opcode::ALL[next(&mut seed) as usize % Opcode::ALL.len()];
                data.push(op as u8);
                for operand in op.operands() {
                    let word = next(&mut seed);
                    match operand {
                        Operand::U8 | Operand::Enum(_) => data.push(word as u8),
                        Operand::U16 => data.extend((word as u16).to_le_bytes()),
                        Operand::F64 => data.extend(((word as f64) / 17.).to_le_bytes()),
                        Operand::Idx("resources" | "derives") => data.extend(0u32.to_le_bytes()),
                        _ => data.extend(word.to_le_bytes()),
                    }
                }
            }
            if i % 5 == 0 {
                data.pop();
            }
            if i % 13 == 0 {
                data.push(255);
            }
        }
        want.clear();
        let mut expected = 0;
        for item in instructions(&data) {
            let Ok(ins) = item else {
                expected = -3;
                break;
            };
            want.extend([
                ins.pc as u64,
                ins.op as u64,
                ins.args[0],
                ins.args[1],
                ins.args[2],
                ins.number.to_bits(),
            ]);
            expected = want.len() as i64;
        }
        let n = k::web_resource_walk(
            0,
            0,
            &data,
            &[data.len() as u64],
            &[0],
            &[],
            &[],
            &[0; 7],
            &[],
            &[],
            &mut [],
            &mut [0],
            &mut [0; 64],
            &mut got,
        )
        .unwrap();
        let same = |n: i64, words: &[u64]| n == expected && (n < 0 || words[..n as usize] == want);
        assert!(
            same(n, &got),
            "case {i} bytes {data:?} expected {expected} {want:?} got {n} {got:?}"
        );
        if n < 0 {
            refused += 1;
        } else {
            passed += 1;
        }
        if n > 0 {
            controls[0] |= !same(0, &[]);
            got[1] ^= 1;
            controls[1] |= !same(n, &got);
        }
    }
    assert!(controls.into_iter().all(|b| b));
    println!("{{\"accepted\":{passed},\"refused\":{refused}}}");
}
