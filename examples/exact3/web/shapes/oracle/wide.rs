// Forwarded actions can expand even when the argument fields are empty.
mod bridge {
    include!("bridge.rs");
}
include!("stock.rs");

fn compact(total: usize, id: u32) -> String {
    use std::fmt::Write;
    let mut result = String::new();
    result.push('(');
    for i in 0..total {
        if i != 0 {
            result.push(',');
        }
        write!(result, "p{i}").unwrap();
    }
    let params = result.len();
    write!(result, ")=>{{$f[{id}](").unwrap();
    result.extend_from_within(1..params);
    result.push_str(");}");
    result
}

fn main() {
    use std::{hint::black_box, time::Instant};
    if std::env::args().nth(1).as_deref() == Some("verify") {
        for count in [0, 1, 16383, 16384, 16385, 32768] {
            let s = stock(count, 7);
            assert_eq!(s, compact(count, 7));
            assert_eq!(s, bridge::emit(21, &[count as u32, 1, 7], &[""]));
        }
        return;
    }
    let k = std::env::args().nth(2).unwrap() == "k";
    let direct = std::env::var_os("SHAPES_DIRECT").is_some();
    let repeat: usize = std::env::args().nth(3).unwrap().parse().unwrap();
    let arity = 16385;
    let start = Instant::now();
    let mut hash = 1u64;
    let mut peak = 0;
    let mut total = 0;
    for i in 0..repeat {
        let count = black_box(arity);
        let id = black_box(i as u32);
        let result = if k {
            bridge::emit(21, &[count, 1, id], &[""])
        } else if direct {
            compact(count as usize, id)
        } else {
            stock(count as usize, id)
        };
        peak = peak.max(result.capacity());
        total += result.capacity();
        for b in result.bytes() {
            hash = hash.wrapping_mul(31).wrapping_add(b as u64);
        }
    }
    let elapsed = start.elapsed().as_nanos();
    println!("{elapsed} {hash} {repeat} {peak} {total}");
}
