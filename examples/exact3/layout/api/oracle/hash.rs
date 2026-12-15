// Feed the original Exact3 streaming hasher and the emitted K bindings
// the same bytes. Save raw stock answers for the Wasm replay.
use exact_layout::no_std_collections::DefaultHasher;
use std::hash::Hasher;
use std::io::{BufWriter, Write};

#[allow(dead_code)]
mod k {
    include!(env!("LA_BINDING"));
}

const SEED: u64 = 0x94d0_49bb_1331_11eb;

fn next(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

fn main() -> std::io::Result<()> {
    let path = std::env::args_os().nth(1).unwrap();
    let mut out = BufWriter::new(std::fs::File::create(path)?);
    let mut state = SEED;
    let mut bytes = vec![0u8; 65536];
    let mut count = 0;
    let mut total = 0;
    let mut writes = 0;
    for i in 0..1_048_576u32 {
        let n = match i % 16384 {
            0 => bytes.len(),
            1 => 0,
            2 => 1,
            3..=17 => (1 << ((i % 16384) - 3)) - 1,
            18..=32 => 1 << ((i % 16384) - 18),
            33..=47 => (1 << ((i % 16384) - 33)) + 1,
            _ => (next(&mut state) % 97) as usize,
        };
        let row = &mut bytes[..n];
        for chunk in row.chunks_mut(8) {
            chunk.copy_from_slice(&next(&mut state).to_le_bytes()[..chunk.len()]);
        }
        match i % 64 {
            0 => row.fill(0),
            1 => row.fill(255),
            2 => row.fill((i >> 6) as u8),
            3 => {
                for (j, b) in row.iter_mut().enumerate() {
                    *b = j as u8;
                }
            }
            4 if n >= 5 => row[..5].copy_from_slice(&[0x5c, 0x0a, 0xc0, 0x80, 0xff]),
            _ => {}
        }
        let split = match i % 11 {
            0 => 0,
            1 => n,
            2 => n / 2,
            _ => next(&mut state) as usize % (n + 1),
        };
        let mut stock = DefaultHasher::new();
        let initial = stock.finish();
        let seed = k::la_hash_seed(0).expect("K new");
        let other = k::la_hash_seed(1).expect("K default");
        assert_eq!((seed, other), (initial, DefaultHasher::default().finish()));
        stock.write(&row[..split]);
        let prefix = stock.finish();
        stock.write(&[]);
        stock.write(&row[split..]);
        let expected = stock.finish();
        let compare = || {
            let first = k::la_hash_extend(seed, &row[..split])?;
            let empty = k::la_hash_extend(first, &[])?;
            let last = k::la_hash_extend(empty, &row[split..])?;
            let single = k::la_hash_extend(other, row)?;
            Ok::<_, k::LaserError>((
                k::la_hash_finish(first)?,
                empty,
                k::la_hash_finish(last)?,
                k::la_hash_finish(single)?,
            ))
        };
        let actual = compare();
        assert_eq!(
            actual,
            Ok((prefix, prefix, expected, expected)),
            "seed {SEED:x} case {i} split {split} input {row:?}"
        );
        out.write_all(&(n as u32).to_le_bytes())?;
        out.write_all(&(split as u32).to_le_bytes())?;
        out.write_all(&initial.to_le_bytes())?;
        out.write_all(&prefix.to_le_bytes())?;
        out.write_all(&expected.to_le_bytes())?;
        out.write_all(row)?;
        count += 1;
        total += n;
        writes += 4;
    }
    out.flush()?;
    println!("{count} {total} {writes} {SEED:x}");
    Ok(())
}
