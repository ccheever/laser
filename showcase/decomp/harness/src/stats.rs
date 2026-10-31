// [inferred] Mix counters on already checked corpus blocks; excluded from timing.
use crate::{Arm, Pack, run};
#[derive(Default)]
struct Mix {
    tokens: usize,
    length_bytes: usize,
    literal_bytes: usize,
    small_bytes: usize,
    large_bytes: usize,
    small_matches: usize,
    large_matches: usize,
    overlap_small: usize,
    overlap_large: usize,
}
fn extended(src: &[u8], i: &mut usize, mut len: usize, c: &mut Mix) -> usize {
    loop {
        let x = src[*i] as usize;
        *i += 1;
        c.length_bytes += 1;
        len += x;
        if x != 255 {
            return len;
        }
    }
}
pub fn stats(path: &str) -> Result<(), String> {
    let pack = Pack::read(path)?;
    let mut c = Mix::default();
    for b in &pack.blocks {
        if run(Arm::Rust, &b.src, &mut vec![0; b.decoded], 0) != b.decoded as i32 {
            return Err("stats require a valid block".into());
        }
        let mut i = 0;
        while i < b.src.len() {
            let token = b.src[i];
            i += 1;
            c.tokens += 1;
            let mut lit = (token >> 4) as usize;
            if lit == 15 {
                lit = extended(&b.src, &mut i, lit, &mut c);
            }
            c.literal_bytes += lit;
            i += lit;
            if i == b.src.len() {
                break;
            }
            let off = u16::from_le_bytes([b.src[i], b.src[i + 1]]) as usize;
            i += 2;
            let mut len = (token & 15) as usize + 4;
            if token & 15 == 15 {
                len = extended(&b.src, &mut i, len, &mut c);
            }
            if off < 16 {
                c.small_bytes += len;
                c.small_matches += 1;
                if len > off {
                    c.overlap_small += 1;
                }
            } else {
                c.large_bytes += len;
                c.large_matches += 1;
                if len > off {
                    c.overlap_large += 1;
                }
            }
        }
    }
    println!(
        "{{\"bytes\":{},\"compressed\":{},\"tokens\":{},\"length_bytes\":{},\"literal_bytes\":{},\"small_match_bytes\":{},\"large_match_bytes\":{},\"small_matches\":{},\"large_matches\":{},\"small_overlapping_matches\":{},\"large_overlapping_matches\":{}}}",
        pack.bytes,
        pack.compressed,
        c.tokens,
        c.length_bytes,
        c.literal_bytes,
        c.small_bytes,
        c.large_bytes,
        c.small_matches,
        c.large_matches,
        c.overlap_small,
        c.overlap_large
    );
    Ok(())
}
