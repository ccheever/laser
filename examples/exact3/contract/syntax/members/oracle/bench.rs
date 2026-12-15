use contract_syntax::tool::Tool;
use std::hint::black_box;
use std::time::Instant;

fn run(k: bool) -> (u128, usize, usize) {
    let inputs = [
        ("view", "returns"),
        ("α", "available"),
        ("refresh", "fails"),
        ("edit", ""),
    ];
    let mut bytes = 0;
    let mut check = 0;
    let start = Instant::now();
    for i in 0..100_000 {
        let (tool, clause) = black_box(inputs[i % 4]);
        let result = if k {
            let mut s = vec![0; tool.len() + clause.len() + 6];
            let n = members::cs_tool_derive(tool.as_bytes(), clause.as_bytes(), &mut s).unwrap();
            assert_eq!(n as usize, s.len());
            String::from_utf8(s).unwrap()
        } else {
            Tool::derive(tool, clause)
        };
        bytes += result.capacity();
        check += black_box(result).bytes().map(usize::from).sum::<usize>();
    }
    (start.elapsed().as_nanos(), bytes, check)
}

fn main() {
    println!("pair,rust_ns,k_ns,rust_output_capacity,k_output_capacity,checksum");
    for i in 0..10 {
        let first = run(i % 2 == 1);
        let last = run(i % 2 == 0);
        let (r, k) = if i % 2 == 0 {
            (first, last)
        } else {
            (last, first)
        };
        assert_eq!(r.2, k.2);
        if i > 0 {
            println!("{i},{},{},{},{},{}", r.0, k.0, r.1, k.1, k.2);
        }
    }
}
