#[path = "live_reader.rs"] mod reader;
fn main() {
    let mut old = 0;
    let mut seed = 1247u32;
    for n in [0, 1, 16383, 16384, 16385, u32::MAX, 2, 5, 5, 0].into_iter()
        .chain((0..10).map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed % 18000
        })) {
        let p = reader::prepare(n as usize);
        if p.is_null() {
            println!("{old} {n} -1");
        } else {
            let bytes = unsafe { std::slice::from_raw_parts_mut(p, n as usize) };
            assert!(bytes.iter().enumerate().all(|(i,b)| *b == if i < old as usize { 7 } else { 0 }));
            bytes.fill(7);
            println!("{old} {n} {n}");
            old = n;
        }
    }
}
