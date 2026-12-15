//! Binary fixtures for the standalone and freestanding executables.
use exact_game_music::*;
use std::io::{self, Write};

fn main() {
    let mut raw = io::BufWriter::new(io::stdout().lock());
    let mut seed = 0xa41d09d5u32;
    for channels in [1, 2] {
        let meta = TrackMeta {
            channels,
            sample_rate: 48000,
            loop_start_frame: 17,
            loop_end_frame: 987,
            frames_per_bar: 877,
        };
        for i in 0..48 {
            let mut src = vec![];
            for j in 0..1024 * channels {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                src.push(match i {
                    0 => -0.0,
                    1 => 1.0,
                    2 => -1.0,
                    3 => f32::INFINITY,
                    4 => f32::from_bits(0x7f800001),
                    5..=12 => f32::from_bits(seed),
                    13..=20 => (j as f32 - 1024.5) / 32767.0,
                    _ => (seed as i32) as f32 / 2147483648.0,
                });
            }
            let encoded = encode_exm1(&src, meta).unwrap();
            let h = parse_exm1_header(&encoded).unwrap();
            let block = h.block_slice(&encoded, 0).unwrap();
            let mut pcm = vec![0.0; 2048];
            assert_eq!(decode_exm1_block(&h, 0, block, &mut pcm).unwrap(), 1024);
            raw.write_all(&[channels as u8]).unwrap();
            for sample in src {
                raw.write_all(&sample.to_le_bytes()).unwrap();
            }
            raw.write_all(block).unwrap();
            for sample in pcm {
                raw.write_all(&sample.to_le_bytes()).unwrap();
            }
        }
    }
}
