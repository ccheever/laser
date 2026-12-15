mod adapter {
    include!(env!("ADAPTER"));
}
include!(concat!(env!("TMPDIR"), "/reference.rs"));

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let k = args[2] == "k";
    let n: usize = args[3].parse().unwrap();
    let mut checksum: u64 = 0;
    let mut total = 0;
    let mut largest = 0;
    #[cfg(not(dom_trial))]
    let inputs = [
        ("function putBack(saved){", false),
        ("βrestore(saved);turn.error=error;🐾", true),
        ("", false),
        ("function putBack(saved){function putBack(saved){", false),
    ];
    #[cfg(dom_trial)]
    let inputs = include!(concat!(env!("TMPDIR"), "/dom_inputs.rs"));
    let start = std::time::Instant::now();
    for _ in 0..n {
        for row in std::hint::black_box(inputs) {
            #[cfg(dom_trial)]
            let result = {
                let (s, flags, pins, placement) = row;
                if k {
                    adapter::extended(12, flags, s, pins, placement, 0, 0)
                } else {
                    dom(s, flags & 1 != 0, pins, flags & 2 != 0, placement)
                }
            };
            #[cfg(not(dom_trial))]
            let result = {
                let (s, cold) = row;
                if k {
                    adapter::emit(0, cold.into(), s)
                } else {
                    rollback(s, cold)
                }
            };
            let text = result.unwrap_or_else(|s| s);
            largest = largest.max(text.capacity());
            total += text.capacity();
            for b in text.bytes() {
                checksum = checksum.wrapping_mul(31).wrapping_add(b.into());
            }
        }
    }
    println!(
        "{} {checksum} {} {largest} {total}",
        start.elapsed().as_nanos(),
        n * inputs.len()
    );
}
