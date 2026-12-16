#![allow(dead_code, unused_imports)]
mod k {
    include!(env!("STORE_BINDINGS"));
}
mod bytes;
struct Stream(u32);
impl Stream {
    fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
}

fn main() {
    let seed = 0x1183_0043;
    let mut stream = Stream(seed);
    let (mut cases, mut messages, mut receipts) = (0, 0, 0);
    for case in 0..1_000_000 {
        let payload = stream.next().to_le_bytes();
        let (text, bytes) = bytes::compare(case, &mut stream, &payload);
        cases += 1;
        messages += u32::from(text);
        receipts += u32::from(bytes);
    }
    println!("{seed},{cases},{messages},{receipts}");
}
