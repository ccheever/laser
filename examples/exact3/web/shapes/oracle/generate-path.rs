// Pinned row projection over a sequence returned by the instruction decoder.
#[derive(PartialEq)]
enum Opcode {
    Field,
    Return,
    Other,
}
struct Instruction {
    op: Opcode,
    args: [u64; 1],
}
// PATH
fn compare_path(i: usize, seed: &mut u64) {
    let mut a = vec![];
    let mut ops = vec![];
    let n = if i == 0 { 65535 } else { next(seed) % 10 };
    for j in 0..n {
        let tag = if i % 2 == 0 && j != 0 {
            if j + 1 == n {
                2
            } else {
                1
            }
        } else if j == 0 {
            i & 255
        } else {
            next(seed) % 4
        };
        let value = next(seed) as u32;
        a.extend([tag as u32, value]);
        ops.push(Instruction {
            op: match tag {
                1 => Opcode::Field,
                2 => Opcode::Return,
                _ => Opcode::Other,
            },
            args: [value as u64],
        });
    }
    let expected = path(ops)
        .map(|(_, indices)| {
            use std::fmt::Write;
            let mut s = String::from("P");
            for k in indices {
                write!(s, ",{k}").unwrap();
            }
            s
        })
        .unwrap_or_default();
    assert_eq!(
        crate::shapes_bridge::emit(40, &a, &[]),
        expected,
        "path {i} {a:?}"
    );
}
