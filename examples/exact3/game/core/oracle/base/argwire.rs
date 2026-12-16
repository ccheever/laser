use exact_game_core::data::{Data, DecodeError, Reader, Wire, Writer};
use std::io::{self, Write};

#[allow(dead_code)]
mod k {
    include!(env!("WIRE_ABI"));
}

// A scalar type reads its value and finishes under the evolving reader,
// exactly like the game's erased argument callback.
fn one<T: Data>(src: &[u8], bits: fn(T) -> u64) -> Result<(u64, Vec<u8>), DecodeError> {
    let wire = Wire::default();
    let mut r = Reader::evolving(src, &wire);
    let value = T::decode(&mut r)?;
    r.finish()?;
    let mut w = Writer::new();
    value.encode(&mut w);
    Ok((bits(value), w.as_bytes().to_vec()))
}

fn reference(tag: u32, src: &[u8]) -> (u64, u32, u32, Vec<u8>) {
    let result = match tag {
        0 => one::<()>(src, |_| 0),
        1 => one::<bool>(src, u64::from),
        2 => one::<u32>(src, u64::from),
        3 => one::<u64>(src, |v| v),
        4 => one::<f32>(src, |v| u64::from(v.to_bits())),
        5 => one::<f64>(src, f64::to_bits),
        _ => unreachable!(),
    };
    match result {
        Ok((bits, encoded)) => (bits, 0, 0, encoded),
        Err(error) => {
            let (code, offset) = match error {
                DecodeError::End { at } => (1, at),
                DecodeError::Invalid { at, .. } => (2, at),
                _ => panic!("{error}"),
            };
            (0, code, offset as u32, error.to_string().into_bytes())
        }
    }
}

fn main() {
    let control = std::env::var("GC_WIRE_CONTROL").unwrap_or_default();
    let mut output = io::BufWriter::new(io::stdout().lock());
    let mut seed = 0x46edc70abe60752fu64;
    let mut counts = [0u64; 3];
    for i in 0..1_000_008usize {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let tag = i % 6;
        let width = [0, 1, 4, 8, 4, 8][tag];
        let index = i / 6;
        let raw = match index {
            0 => 0,
            1 => 1,
            2 => u64::MAX,
            3 => 0x7ff0000000000000,
            4 => 0xff800000,
            5 => 0x8000000000000000,
            6 => 0x80000000,
            7 => 0x7ff234567fa12345,
            _ => seed,
        };
        let mut bytes = [0u8; 12];
        bytes[..8].copy_from_slice(&raw.to_le_bytes());
        bytes[8..].copy_from_slice(&(seed as u32).to_be_bytes());
        let mut n = if index < 8 || seed >> 62 == 0 { width } else { (seed >> 24) as usize % 13 };
        if tag == 1 && index < 256 {
            bytes[0] = index as u8;
            n = 1;
        }
        let src = &bytes[..n];
        let (bits, code, offset, message) = reference(tag as u32, src);
        let mut dst = [0xffu8; 64];
        let mut info = [u32::MAX; 3];
        let mut got = if control == "skip" {
            0
        } else {
            k::gc_wire_trace(tag as u32, src, &mut dst, &mut info).unwrap()
        };
        if control == "replace" {
            got ^= 1;
        }
        if got != bits || info != [code, offset, message.len() as u32] || !dst.starts_with(&message) {
            eprintln!("Mismatch at {i} tag {tag} input {src:?}, Rust {bits} {code} {offset} {message:?}, K {got} {info:?} {dst:?}");
            std::process::exit(1);
        }
        counts[code as usize] += 1;
        let mut record = [0u8; 96];
        record[..5].copy_from_slice(&[tag as u8, n as u8, code as u8, offset as u8, message.len() as u8]);
        record[8..16].copy_from_slice(&bits.to_le_bytes());
        record[16..16+n].copy_from_slice(src);
        record[32..32+message.len()].copy_from_slice(&message);
        output.write_all(&record).unwrap();
    }
    output.flush().unwrap();
    eprintln!("Native accepted {} ended {} invalid {}", counts[0], counts[1], counts[2]);
}
