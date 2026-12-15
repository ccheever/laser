use std::{hint::black_box, time::Instant};
mod k {
    include!(env!("K_ABI"));
}
#[derive(Debug)]
enum RuntimeFault {
    MemoryLimitExceeded { limit_bytes: usize },
}
#[derive(Debug)]
enum ReplyDecodeErr {
    Fault(RuntimeFault),
}
include!("writer.rs");
mod shipping {
    include!(env!("SHIPPING"));
}
mod adapter {
    use super::{ReplyDecodeErr, RuntimeFault};
    use std::hint::black_box;
    include!("writer_k.rs");
    mod strings {
        include!(env!("ADAPTER"));
    }
    pub(super) fn run(input: &[u8], limit: usize, expected: &[u8]) -> (usize, impl FnMut()) {
        let mut w = ReplyWriter::new(limit);
        w.write_utf16(input).unwrap();
        assert_eq!(w.out, expected);
        let cap = w.out.capacity();
        (cap, move || {
            w.out.clear();
            w.write_utf16(black_box(input)).unwrap();
            black_box(w.out.as_slice());
        })
    }
}

fn two_pass(input: &[u8], dst: &mut [u8]) -> usize {
    let chars = || {
        char::decode_utf16(
            input
                .as_chunks::<2>()
                .0
                .iter()
                .copied()
                .map(u16::from_le_bytes),
        )
        .map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER))
    };
    let n: usize = chars().map(char::len_utf8).sum();
    if n > MAX_COUNT || n + 5 > dst.len() {
        return 0;
    }
    dst[0] = 2;
    dst[1..5].copy_from_slice(&(u32::try_from(n).unwrap()).to_le_bytes());
    let mut pos = 5;
    for ch in chars() {
        pos += ch.encode_utf8(&mut dst[pos..]).len();
    }
    pos
}

fn main() {
    let raw: Vec<u8> = "Memo 🏔️ and 日程. "
        .repeat(64)
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    let limit = raw.len() * 2;
    let mut w = ReplyWriter::new(limit);
    w.write_utf16(&raw).unwrap();
    let mut kd = vec![0; limit];
    let mut rd = vec![0; limit];
    let n = k::ibx_string(&raw, true, &mut kd, 0, limit as u64).unwrap() as usize;
    assert_eq!(&kd[..n], w.out);
    assert_eq!(two_pass(&raw, &mut rd), n);
    assert_eq!(&rd[..n], w.out);
    let expected = w.out.clone();
    let (ac, mut adapted) = adapter::run(&raw, limit, &expected);
    println!(
        "input={} output={} shipping_cap={} rust_cap={} k_cap={} adapted_cap={}",
        raw.len(),
        n,
        w.out.capacity(),
        rd.capacity(),
        kd.capacity(),
        ac
    );
    let mut shipping = || {
        w.out.clear();
        w.write_utf16(black_box(&raw)).unwrap();
        black_box(w.out.as_slice());
    };
    let mut rust = || {
        let m = two_pass(black_box(&raw), &mut rd);
        black_box(&rd[..m]);
    };
    let mut laser = || {
        let m = k::ibx_string(black_box(&raw), true, &mut kd, 0, limit as u64).unwrap();
        black_box(&kd[..m as usize]);
    };
    // Repeat the exact shipping call for the noise column.
    let mut calls: [&mut dyn FnMut(); 4] = [&mut shipping, &mut rust, &mut laser, &mut adapted];
    println!("shipping_ns,two_pass_ns,k_ns,adapter_ns,shipping_repeat_ns");
    for r in 0..23 {
        let mut ns = [0u128; 5];
        for j in 0..5 {
            let i = if r % 2 == 0 { j } else { 4 - j };
            let f = &mut calls[i % 4];
            let start = Instant::now();
            for _ in 0..500 {
                f();
            }
            ns[i] = start.elapsed().as_nanos();
        }
        if r >= 2 {
            println!("{},{},{},{},{}", ns[0], ns[1], ns[2], ns[3], ns[4]);
        }
    }
}
