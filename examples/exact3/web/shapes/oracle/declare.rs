// Include the pinned definition and declare method verbatim.
include!("view.rs");

fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}

fn main() {
    pages();
    let mut state = 40731u32;
    for n in [0, 1, 9, 10, 99, 100, 400, 4096] {
        let mut v = ViewFunctions::default();
        v.bodies.resize(n, String::new());
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let body = format!("return 'λ{}'", state);
        let (arg, expr) = match n {
            0 => ("", ""),
            1 => ("_,k,env", "return env[0]"),
            _ => ("k,$p", body.as_str()),
        };
        let name = v.declare(arg, expr);
        let out = format!("{name}\n{}", v.bodies.last().unwrap());
        println!(
            "1\t{n}\t0,{},{}\t{}{}\t{}",
            arg.len(),
            arg.len() + expr.len(),
            hex(arg),
            hex(expr),
            hex(&out)
        );
    }
}

// Independent windows of the original comma lists, closures and requests.
// The leading byte is transport framing. A full page may need an empty
// final pull. The high word lets the test seek without a huge allocation.
fn page(kind: u32, at: u64, size: u32, tail: &[u32], expected: &str) {
    let mut args = vec![kind, at as u32, (at >> 32) as u32, size];
    args.extend(tail);
    let words = args
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",");
    println!("72\t{words}\t0\t\t{}", hex(expected));
}

fn pages() {
    for (kind, args, parts) in [
        (0, vec![0, 0], vec![]),
        (0, vec![3, 0], vec!["\0\x30\0", ",\0\x31\0", ",\0\x32\0"]),
        (21, vec![0, 0, 0, 0], vec!["(", ")=>{", "\0\x30\0", "}"]),
        (
            21,
            vec![1, 3, 0, 0],
            vec![
                "(",
                "p1",
                ",p2",
                ")=>{",
                "((p0)=>{",
                "\0\x30\0",
                "})(\0\x31\0);",
                "}",
            ],
        ),
        (
            21,
            vec![2, 1, 1, 7],
            vec![
                "(",
                ")=>{",
                "((p0)=>{",
                "((p1)=>{",
                "$f[7](",
                "p0",
                ",p1",
                ");",
                "})(\0\x32\0);",
                "})(\0\x31\0);",
                "}",
            ],
        ),
        (
            21,
            vec![0, 2, 1, 0],
            vec!["(", "p0", ",p1", ")=>{", "$f[0](", "p0", ",p1", ");", "}"],
        ),
        (28, vec![1, 2, 0, 0, 0, 0, 0, 0], vec!["N", "C", "C", "T"]),
        (28, vec![1, 1, 1, 0, 0, 0, 0, 0], vec!["N", "C"]),
        (
            28,
            vec![0, 1, 2, 1, 1, 1, 1, 1],
            vec!["N", "P", "P", "A", "S", "E"],
        ),
        (28, vec![0, 0, 1, 0, 1, 1, 1, 0], vec!["N", "S"]),
        (28, vec![0, 0, 1, 0, 1, 0, 1, 1], vec!["N"]),
        (28, vec![0, 0, 0, 0, 0, 1, 0, 1], vec!["N"]),
    ] {
        for size in [1, 3, 32] {
            for at in (0..=parts.len()).step_by(size) {
                let end = (at + size).min(parts.len());
                let prefix = if end - at == size { "+" } else { "." };
                page(
                    kind,
                    at as u64,
                    size as u32,
                    &args,
                    &format!("{prefix}{}", parts[at..end].concat()),
                );
            }
        }
    }
    let m = u32::MAX;
    page(
        0,
        1 << 32,
        2,
        &[1, 1],
        ".,\0\x34\x32\x39\x34\x39\x36\x37\x32\x39\x36\0",
    );
    page(21, m as u64, 3, &[0, m, 1, 7], "+,p4294967294)=>{$f[7](");
    page(21, (1 << 32) + 2, 1, &[0, m, 1, 7], "+p0");
    page(28, 1 << 32, 2, &[0, 1, m, 1, 1, 1, 1, 1], "+AS");
    page(28, m as u64, 3, &[1, m, 0, 0, 0, 0, 0, 0], ".CT");
}
