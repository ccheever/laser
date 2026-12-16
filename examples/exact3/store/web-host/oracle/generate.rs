// Compare typed results including byte order, alias offsets, duplicates,
// deletions and refusal payloads. Both decoders borrow this same buffer.
#[path = "store/web-host/src/packet.rs"]
mod candidate;
#[path = "original.rs"]
mod original;
fn next(s: &mut u64) -> u32 {
    *s = s.wrapping_mul(6364136223846793005).wrapping_add(1);
    (*s >> 32) as u32
}
fn main() {
    let mut seed = 31;
    let mut counts = [0u64; 3];
    let mut accepted = [0u64; 3];
    let mut bytes = Vec::new();
    for i in 0..1_000_000u32 {
        bytes.clear();
        let count = next(&mut seed) % 5;
        let mode = i % 4;
        if mode != 1 {
            bytes.extend(count.to_le_bytes())
        }
        for k in 0..if mode == 1 { 2 } else { count } {
            let n = next(&mut seed) % 9;
            let v = next(&mut seed) % 9;
            if mode == 1 {
                let tag = if i & 4 == 0 {
                    (next(&mut seed) % 3) as u8
                } else {
                    next(&mut seed) as u8
                };
                bytes.push(tag);
                if tag == 0 {
                    continue;
                }
            }
            bytes.extend(n.to_le_bytes());
            let delete = mode >= 2 && next(&mut seed) % 4 == 0;
            if mode >= 2 {
                bytes.extend(if delete { u32::MAX } else { v }.to_le_bytes())
            }
            for _ in 0..n {
                bytes.push(if i & 32 == 0 {
                    k as u8
                } else {
                    next(&mut seed) as u8
                })
            }
            if mode >= 2 && !delete {
                for _ in 0..v {
                    bytes.push(next(&mut seed) as u8)
                }
            }
        }
        if mode == 1 {
            bytes.extend(next(&mut seed).to_le_bytes())
        }
        let at = next(&mut seed) as usize % bytes.len();
        match next(&mut seed) % 7 {
            0 => bytes.truncate(at),
            1 => bytes.push(0),
            2 => bytes[at] ^= 255,
            _ => {}
        }
        let a = original::Packet::new(&bytes);
        let b = candidate::Packet::new(&bytes);
        let keys = a.keys();
        let other = b.keys();
        assert_eq!(keys, other, "keys {i} {bytes:?}");
        if let (Ok(left), Ok(right)) = (&keys, &other) {
            for (x, y) in left.iter().zip(right) {
                assert_eq!(x.as_ptr(), y.as_ptr())
            }
        }
        accepted[0] += keys.is_ok() as u64;
        let reverse = i & 16 != 0;
        let r = original::Packet::new(&bytes).range(reverse);
        let t = candidate::Packet::new(&bytes).range(reverse);
        accepted[1] += r.is_ok() as u64;
        assert_eq!(
            r.map(|x| (x.lo, x.hi, x.limit, x.reverse)),
            t.map(|x| (x.lo, x.hi, x.limit, x.reverse)),
            "range {i} {bytes:?}"
        );
        let batch = original::Packet::new(&bytes).batch();
        assert_eq!(
            batch,
            candidate::Packet::new(&bytes).batch(),
            "batch {i} {bytes:?}"
        );
        accepted[2] += batch.is_ok() as u64;
        for n in &mut counts {
            *n += 1
        }
    }
    for (key, value) in [(1024u32, 0), (1025, 0), (1, 4194297), (1, 4194298)] {
        bytes.clear();
        bytes.extend(1u32.to_le_bytes());
        bytes.extend(key.to_le_bytes());
        bytes.extend((value as u32).to_le_bytes());
        bytes.resize(12 + key as usize + value, 1);
        let a = original::Packet::new(&bytes).batch();
        assert_eq!(a, candidate::Packet::new(&bytes).batch());
        accepted[2] += a.is_ok() as u64;
        counts[2] += 1
    }
    println!("{{\"inputs\":{counts:?},\"accepted\":{accepted:?}}}");
}
