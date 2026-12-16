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
    let mut invalid_reference = 0;
    let mut passed = 0;
    let fault = std::env::args().nth(1);
    let mut panes = 0;
    let mut i = 0u32;
    while panes < 1_000_000 {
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
        let mut pane = false;
        let mut dangling = false;
        let mut expected = 0;
        for item in instructions(&data) {
            let Ok(ins) = item else {
                expected = -3;
                break;
            };
            let resource = ins.op.operands().contains(&Operand::Idx("resources"));
            // Truncation followed by a tag may complete an index with a
            // high byte. Rust decodes the integer but active::visit would
            // index beyond the one-row test plan. Count this separately.
            if (resource || ins.op == Opcode::LoadDerive) && ins.args[0] != 0 {
                dangling = true;
                break;
            }
            pane |= resource;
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
        let n = if fault.as_deref() == Some("skip") {
            0
        } else {
            k::web_resource_walk(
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
            .unwrap()
        };
        if n > 0 && fault.as_deref() == Some("replace") {
            got[1] ^= 1;
        }
        if dangling {
            assert_eq!(n, -3, "dangling reference at {i} {data:?}");
            invalid_reference += 1;
            i += 1;
            continue;
        }
        let same = |n: i64, words: &[u64]| n == expected && (n < 0 || words[..n as usize] == want);
        if !same(n, &got) {
            println!(
                "walk mismatch at {i} bytes {data:?} expected {expected} {want:?} got {n} {:?}",
                &got[..n.max(0) as usize]
            );
            std::process::exit(1);
        }
        if n < 0 {
            refused += 1;
        } else {
            passed += 1;
            let answer = match fault.as_deref() {
                Some("skip-pane") => 0,
                Some("replace-pane") => {
                    1 - k::web_resource_pane_inputs(1, 1, 1, &got[..n as usize]).unwrap()
                }
                _ => k::web_resource_pane_inputs(1, 1, 1, &got[..n as usize]).unwrap(),
            };
            if answer != pane as i32 {
                println!("pane mismatch at {i} bytes {data:?} expected {pane} got {answer}");
                std::process::exit(1);
            }
            panes += 1;
        }
        i += 1;
    }
    // A chain with a visit in its deepest arm needs no native recursion.
    let none = u32::MAX;
    let depth = 16384;
    let nodes = [
        0,
        none,
        none,
        0,
        0,
        0,
        0,
        0,
        0,
        none,
        depth - 1,
        0,
        0,
        1,
        0,
        0,
    ];
    let mut regions = Vec::new();
    for a in 0..depth {
        let (parent, arm) = if a == 0 { (0, none) } else { (none, a - 1) };
        regions.extend([0, parent, arm, 0, 0, 0, 0, 0, a, 1]);
    }
    let arms: Vec<_> = (0..depth).collect();
    let mut choices = vec![none; arms.len()];
    let component = vec![0; arms.len()];
    for expected in [1, 0] {
        assert_eq!(
            k::web_resource_navigation_shell(
                0,
                &nodes,
                &regions,
                &arms,
                &[0, 51, 0, 0, 0],
                &[],
                &[],
                &choices,
                &choices,
                &component
            )
            .unwrap(),
            expected
        );
        choices[8192] = 1;
    }
    println!("{{\"accepted\":{passed},\"refused\":{refused},\"pane\":{panes},\"depth\":{depth},\"dangling\":{invalid_reference}}}");
}
