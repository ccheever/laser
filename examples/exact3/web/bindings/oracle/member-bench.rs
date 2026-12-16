// Same post-lowering inputs, including the two arm options. Both sides
// return an owned string and include the spread operator in the checksum.
mod web_k {
    include!(env!("BINDINGS"));
}
mod exact_plan {
    pub enum RegionKind {
        When,
        Match,
        Each,
    }
}
include!(concat!(env!("TMPDIR"), "/reference.rs"));

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let k = args[2] == "k";
    let n: usize = args[3].parse().unwrap();
    let mut checksum = 0u64;
    let mut largest = 0;
    let mut total = 0;
    let start = std::time::Instant::now();
    for _ in 0..n {
        for (kind, flags) in std::hint::black_box([(0, 25u32), (1, 15), (2, 11), (2, 6)]) {
            let subject = "items[0]".to_string();
            let key = "keyOf(v3)".to_string();
            let v = "v3".to_string();
            let x = (flags & 2 != 0).then(|| "x3".to_string());
            let arms = [
                (flags & 8 != 0).then(|| "[a,b]".to_string()),
                (flags & 16 != 0).then(|| "[c]".to_string()),
            ];
            let result = if k {
                let mut dst = vec![0; 512];
                let n = web_k::web_bindings_member_region(
                    kind,
                    flags,
                    77,
                    subject.as_bytes(),
                    v.as_bytes(),
                    x.as_deref().unwrap_or_default().as_bytes(),
                    key.as_bytes(),
                    arms[0].as_deref().unwrap_or_default().as_bytes(),
                    arms[1].as_deref().unwrap_or_default().as_bytes(),
                    &mut dst,
                )
                .unwrap();
                dst.truncate(n.try_into().unwrap());
                String::from_utf8(dst).unwrap()
            } else {
                use exact_plan::RegionKind::*;
                let region = match kind {
                    0 => When,
                    1 => Match,
                    _ => Each,
                };
                member_reference(
                    region,
                    77,
                    flags & 1 != 0,
                    flags & 2 != 0,
                    flags & 4 != 0,
                    subject,
                    v,
                    x,
                    key,
                    &arms,
                )
            };
            largest = largest.max(result.capacity());
            total += result.capacity();
            for byte in result.bytes() {
                checksum = checksum.wrapping_mul(31).wrapping_add(byte.into());
            }
        }
    }
    println!(
        "{} {checksum} {} {largest} {total}",
        start.elapsed().as_nanos(),
        n * 4
    );
}
