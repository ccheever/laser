// Record the sharing topology while editing ordinary, rare and cold blocks.
use exact_kernel_style::generated::{Cold, Ordinary, Rare};
use std::sync::Arc;

fn main() {
    // Each pair holds a 1 and a 0 until first written. Observe exact bits,
    // including -0 and NaN, without relying on floating-point equality.
    macro_rules! trace {
        ($tag:expr, $ty:ty, $one:ident, $zero:ident, $seed:expr) => {{
            let mut row: [$ty; 4] = std::array::from_fn(|_| Default::default());
            let mut data = vec![$tag];
            let mut rng: u32 = $seed;
            for step in 0..48 {
                rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
                let mut dst = (rng >> 30) as usize;
                let mut src = ((rng >> 24) & 3) as usize;
                let mut op = ((rng >> 20) & 3) as u8;
                let mut value = rng;
                // Establish two aliases, then detach and reuse freed storage.
                match step {
                    0 => (op, dst, value) = (2, 0, 0x7fc01234),
                    1 => (op, dst, src) = (0, 1, 0),
                    2 => (op, dst, src) = (0, 2, 1),
                    3 => (op, dst, value) = (3, 1, 0x80000000),
                    4 => (op, dst, src) = (0, 2, 2),
                    5 => (op, dst) = (1, 0),
                    6 => (op, dst) = (1, 2),
                    7 => (op, dst, value) = (3, 3, 0x7f800000),
                    44..=47 => (op, dst) = (1, step - 44),
                    _ => {}
                }
                match op {
                    0 => row[dst] = row[src].clone(),
                    1 => row[dst] = Default::default(),
                    2 => row[dst].$one = f32::from_bits(value),
                    _ => row[dst].$zero = f32::from_bits(value),
                }
                data.extend([op, dst as u8, src as u8]);
                data.extend(value.to_le_bytes());
                for x in &row {
                    data.extend(x.$one.to_bits().to_le_bytes());
                    data.extend(x.$zero.to_bits().to_le_bytes());
                    let mut peers: u8 = 0;
                    if let Some(arc) = x.rows() {
                        for (index, other) in row.iter().enumerate() {
                            if other.rows().is_some_and(|b| Arc::ptr_eq(arc, b)) {
                                peers |= 1 << index;
                            }
                        }
                        assert_eq!(peers.count_ones() as usize, Arc::strong_count(arc));
                    }
                    data.push(peers);
                }
            }
            print!("blocks ");
            for byte in data {
                print!("{byte:02x}");
            }
            println!();
        }};
    }
    for seed in [0, 7, 13, 0x7fffffff, 0xdeadbeef, u32::MAX] {
        trace!(0, Ordinary, opacity, row_gap, seed);
        trace!(1, Rare, zoom, outline_offset, seed);
        trace!(2, Cold, scale, rotate, seed);
    }
}
