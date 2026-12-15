#[allow(dead_code)]
mod k {
    include!(env!("EVENTS_ABI"));
}
use std::io::Read;
fn main() {
    let mut bytes = Vec::new();
    std::fs::File::open("trace.bin")
        .unwrap()
        .read_to_end(&mut bytes)
        .unwrap();
    let mut data = &bytes[..];
    let mut count = 0;
    while !data.is_empty() {
        let [tick, fold, fault, queued, cleared, taken, src_len, dst_len]: [u64; 8] =
            std::array::from_fn(|i| u64::from_le_bytes(data[i * 8..][..8].try_into().unwrap()));
        let (src, tail) = data[64..].split_at(src_len as usize);
        let (dst, tail) = tail.split_at(dst_len as usize);
        data = tail;
        let mut buf = vec![0; src.len() * 4 + 64];
        let mut rows = vec![0; src.len() * 2 + 16];
        let mut order = vec![0; src.len() / 6 + 2];
        let result = k::gc_input_admit(
            src,
            tick,
            fold != 0,
            fault.try_into().unwrap(),
            queued.try_into().unwrap(),
            cleared,
            &mut rows,
            &mut order,
            &mut buf,
        )
        .unwrap();
        if result.status != 0
            || result.arguments as u64 != taken
            || &buf[..result.length as usize] != dst
        {
            let at = buf
                .iter()
                .zip(dst)
                .position(|(a, b)| a != b)
                .unwrap_or(dst.len());
            panic!("trace {count} tick={tick} fold={fold} fault={fault} {result:?} offset={at} expected={:?} received={:?}", &dst[at..dst.len().min(at+30)], &buf[at..buf.len().min(at+30)]);
        }
        count += 1;
    }
    println!("matched {count} Rust admissions");
}
