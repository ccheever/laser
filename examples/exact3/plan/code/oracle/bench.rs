use exact_plan::{
    asm::{Arg, Asm},
    bytecode::decode,
    bytes::Reader,
    Opcode, StrId,
};
use std::{hint::black_box, time::Instant};
mod k {
    include!(env!("PLAN_CODE"));
}

#[inline(never)]
fn reference(data: &[u8], dst: &mut [u64; 6]) -> u32 {
    let mut reader = Reader::new(data);
    let ins = decode(&mut reader).unwrap();
    *dst = [
        reader.position() as u64,
        ins.op as u64,
        ins.args[0],
        ins.args[1],
        ins.args[2],
        ins.number.to_bits(),
    ];
    0
}
#[inline(never)]
fn candidate(data: &[u8], dst: &mut [u64; 6]) -> u32 {
    k::plan_code_decode(data, 0, dst).unwrap()
}
fn sample(f: fn(&[u8], &mut [u64; 6]) -> u32, inputs: &[Vec<u8>]) -> (u128, u64) {
    let now = Instant::now();
    let mut checksum = 0u64;
    let mut dst = [0; 6];
    for _ in 0..50001 {
        for data in inputs {
            assert_eq!(f(black_box(data), black_box(&mut dst)), 0);
            for v in dst {
                checksum = checksum.rotate_left(5) ^ v;
            }
        }
    }
    (now.elapsed().as_nanos(), black_box(checksum))
}
fn main() {
    let mut data = Vec::new();
    for i in 0..4 {
        let mut a = Asm::new();
        match i {
            0 => a.number(-3.5),
            1 => a.simple(Opcode::Unit),
            2 => a.load_param(257),
            _ => a.op(
                Opcode::Send,
                &[Arg::Idx(24), Arg::Str(StrId(400)), Arg::U16(9)],
            ),
        };
        data.push(a.finish());
    }
    println!("pair,rust_ns,k_ns,rust_repeat_ns,checksum");
    for i in 0..18 {
        let mut trials = [(0, 0); 3];
        for j in 0..3 {
            let index = (i + j) % 3;
            trials[index] = sample(if index == 1 { candidate } else { reference }, &data);
        }
        let [r, k, repeat] = trials;
        assert_eq!(r.1, k.1);
        assert_eq!(r.1, repeat.1);
        if i > 0 {
            println!("{i},{},{},{},{}", r.0, k.0, repeat.0, r.1);
        }
    }
}
