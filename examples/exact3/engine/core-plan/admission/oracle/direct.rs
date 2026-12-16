use exact_plan::Opcode;
use std::{hint::black_box, time::Instant};
include!("abi/admission.rs");

fn original(code: &[u8], op: Opcode) -> u64 {
    exact_core_plan::direct(code, op).map_or(0, |v| (1 << 32) | v as u64)
}

fn emit(code: &[u8], op: Opcode) {
    let bytes = code
        .iter()
        .map(|x| format!("\\x{x:02x}"))
        .collect::<String>();
    println!(
        "cp_direct(code:b\"{bytes}\",load:{})=={}",
        op as u8,
        original(code, op)
    );
}

fn main() {
    let mode = std::env::args().nth(1).unwrap();
    if mode == "vectors" {
        include!("fixtures.rs");
        for op in [Opcode::LoadSlot, Opcode::LoadDerive, Opcode::Str] {
            let mut code = [op as u8, 0, 0, 0, 0, Opcode::Return as u8, 0];
            for n in 0..=7 {
                emit(&code[..n], op)
            }
            for x in [u32::MAX, 0x80000000, 0x01020304, 1] {
                code[1..5].copy_from_slice(&x.to_le_bytes());
                emit(&code[..6], op)
            }
            code[0] ^= 1;
            emit(&code[..6], op);
            code[0] ^= 1;
            code[5] ^= 1;
            emit(&code[..6], op);
        }
    }
    let mut state = 0x37865abc_u32;
    let mut sum = 0u64;
    let mut accepted = 0;
    let mut calls = 0;
    let start = Instant::now();
    for i in 0..1_000_000 {
        calls += 1;
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let op = Opcode::ALL[state as usize % Opcode::ALL.len()];
        let mut bytes = [0; 16];
        bytes[0] = op as u8;
        bytes[1..5].copy_from_slice(&state.to_le_bytes());
        bytes[5] = Opcode::Return as u8;
        match i % 5 {
            1 => bytes[0] = (i / 5) as u8,
            2 => bytes[5] = (i / 5) as u8,
            _ => (),
        }
        let code = black_box(
            &bytes[..if i % 5 == 3 {
                (state >> 28) as usize
            } else {
                6
            }],
        );
        let op = black_box(op);
        let answer = match mode.as_str() {
            "rust" => original(code, op),
            "k" => ffi::cp_direct(code, op as u8).unwrap(),
            "vectors" => {
                if i < 30 {
                    emit(code, op)
                }
                let expected = original(code, op);
                assert_eq!(
                    ffi::cp_direct(code, op as u8).unwrap(),
                    expected,
                    "{code:?} {op:?}"
                );
                expected
            }
            _ => panic!(),
        };
        sum = sum.wrapping_add(black_box(answer));
        accepted += usize::from(answer != 0);
    }
    eprintln!("{} {sum} {accepted} {}", start.elapsed().as_nanos(), calls);
}
