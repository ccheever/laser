// Inputs cross the actual generated ABI. The reference uses the pinned
// collection crates and their SHA implementation, never another K entry.
use exact_collection::Checkpoint;
use exact_collection_api::{origin::collection_id, Row, Value, Wire};
use sha2::{Digest, Sha256};

include!(env!("PW_ABI"));
#[link(name = "pw", kind = "static")]
unsafe extern "C" {}

fn main() {
    let mut seed = 0xe7d2_7216_f763_f387_u64;
    let mut draw = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed >> 32
    };
    let mut cases = 0;
    let mut invalid = 0;
    for i in 0..1_000_000_usize {
        let n = match i % 16 {
            0..=7 => [0, 1, 55, 56, 63, 64, 65, 120][i % 16],
            _ if i % 32767 == 0 => 65537,
            _ => (draw() % 192) as usize,
        };
        let mut a: Vec<u8> = (0..n).map(|_| draw().to_le_bytes()[0] & 127).collect();
        let k = (draw() as usize) % (n + 1);
        match (i / 16) % 8 {
            0 => a.insert(k, (i / 128).to_le_bytes()[0]),
            1 => a.splice(k..k, [0xed, 0xa0, 0x80]).for_each(drop),
            2 => a.extend_from_slice("🦦\r\nα\0".as_bytes()),
            3 => a.extend_from_slice(&[0xf4, 0x90, 0x80, 0x80]),
            4 => a.extend_from_slice(&[0xe0, 0xa0]),
            5 => a.extend_from_slice(&[0xc0, 0x80]),
            6 => a.extend_from_slice(&[0xf4, 0x8f, 0xbf, 0xbf]),
            _ => {}
        }
        let mut b = a.clone();
        match (i / 3) % 4 {
            0 if k < b.len() => b[k] ^= 1,
            1 => b.truncate(k),
            2 => b.push(0),
            _ => {}
        }
        if i % 7 == 0 {
            std::mem::swap(&mut a, &mut b);
        }
        let expected = match (std::str::from_utf8(&a), std::str::from_utf8(&b)) {
            (Ok(app), Ok(name)) => u64::from(collection_id(app, name).unwrap()),
            _ => {
                invalid += 1;
                0x600000000
            }
        };
        assert_eq!(ffi::pw_collection(&a, &b), Ok(expected), "names {i}: {a:?} {b:?}");
        assert_eq!(ffi::pw_same(&a, &b), Ok(a == b), "same {i}: {a:?} {b:?}");

        let rows = [Row {
            shape: 1,
            version: 1,
            fields: vec![Value::Unsigned(draw()), Value::Bytes(a)],
        }];
        let mut wire = Vec::new();
        rows[0].write(&mut wire).unwrap();
        let mut digest: [u8; 32] = Sha256::digest(&wire).into();
        if i % 2 == 0 {
            digest[(i / 2) % 32] ^= 1;
        }
        let saved = Checkpoint::new(1, 1, true, digest);
        let rc = if saved.matches_rows(&rows).unwrap() { 2 } else { 1 };
        assert_eq!(ffi::pw_rows(&wire, &digest), Ok(rc), "rows {i}: {wire:?} {digest:?}");
        let mut state = [0; 9];
        let mut tail = [0; 64];
        let size = 1 + (draw() % 128) as usize;
        for chunk in wire.chunks(size) {
            assert_eq!(ffi::pw_feed(&mut state, &mut tail, chunk, &digest, false),
                       Ok(0), "chunk {i}: {size} {wire:?}");
        }
        assert_eq!(ffi::pw_feed(&mut state, &mut tail, &[], &digest, true),
                   Ok(rc), "feed {i}: {size} {wire:?} {digest:?}");
        cases += 1;
    }
    println!("{cases} {invalid}");
}
