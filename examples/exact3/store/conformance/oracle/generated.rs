use exact_store_api::{Batch, Refusal, RESERVED_PREFIX};
use sc_k::*;
use std::fmt::{self, Debug};

struct Raw<'a>(&'a str);
impl Debug for Raw<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}
fn decode(row: &[u8], start: u32) -> Option<[u32; 4]> {
    let mut pos = start.checked_add(12)?;
    let mut span = [pos; 4];
    for (word, slot) in row
        .get(start as usize..pos as usize)?
        .chunks_exact(4)
        .zip(&mut span[1..])
    {
        pos = pos.checked_add(u32::from_le_bytes(word.try_into().unwrap()))?;
        *slot = pos;
    }
    (pos as usize <= row.len()).then_some(span)
}
fn main() {
    let seed = 0x5ca11ab1u64;
    let mut x = seed;
    let mut count = 0u64;
    let mut encoded = Vec::new();
    let mut step = vec![0; 112000];
    let mut pool = [0; 4096];
    let mut state = [0];
    let mut text = [0; 522];
    let mut out = [0; 1200];
    for group in 0..1000u64 {
        let start = seed + group;
        let mut generator = Generator::new(start);
        assert!(sc_init(start, &mut pool, &mut state).unwrap());
        for i in 0..1000usize {
            macro_rules! compare {
                ($input:expr, $k:expr, $rust:expr) => {
                    assert_eq!($k, $rust, "seed {seed} case {count} input {:?}", $input)
                };
            }
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
            let j = (x >> 20) as usize;
            let tag = count.to_le_bytes()[0];
            encode(generator.next(i), &mut encoded);
            let n =
                sc_next(&pool, &mut state, i as u64, usize::BITS / 8, &mut step).unwrap() as usize;
            compare!((start, i), &step[..n], encoded.as_slice());
            text.fill(tag & 127);
            text[510..514].copy_from_slice("🦀".as_bytes());
            if j % 3 == 0 {
                text[j % 522] = tag;
            }
            let n = match j % 7 {
                0 => 0,
                1 => 512,
                2 => j % 523,
                _ => 508 + (j % 15),
            };
            let t = &text[..n];
            let valid = std::str::from_utf8(t).ok();
            let cut = valid.map_or(u32::MAX, |v| {
                u32::try_from(v.floor_char_boundary(512)).unwrap()
            });
            compare!(t, sc_preview(t).unwrap(), cut);
            let (a, b) = if x & 1 == 0 {
                (t, &b"ok"[..])
            } else {
                (&b"ok"[..], t)
            };
            let n = sc_difference(a, b, &mut out).unwrap() as usize;
            let expected = valid.map_or_else(String::new, |v| {
                let p = preview(&Raw(v));
                if x & 1 == 0 {
                    format!("expected {p}, found ok")
                } else {
                    format!("expected ok, found {p}")
                }
            });
            compare!((a, b), &out[..n], expected.as_bytes());
            let n = sc_display(x, count, b"read", t, &mut out).unwrap() as usize;
            let expected = valid.map_or_else(String::new, |v| {
                Difference {
                    seed: x,
                    step: count as usize,
                    operation: "read",
                    detail: v.into(),
                }
                .to_string()
            });
            compare!(t, &out[..n], expected.as_bytes());
            let n = sc_refusal(7, 0, 0, t, &mut out).unwrap() as usize;
            let expected =
                valid.map_or_else(String::new, |v| Refusal::HostFailure(v.into()).to_string());
            compare!(t, &out[..n], expected.as_bytes());
            let other = if j % 3 == 0 { t } else { &x.to_le_bytes()[..] };
            compare!(
                (t, other),
                sc_reply(true, true, t, other).unwrap(),
                if t == other { 0 } else { 3 }
            );

            let mut row = [tag; 80];
            for k in 0..3 {
                let size = if j % 13 == k {
                    u32::MAX
                } else {
                    u32::from(x.to_le_bytes()[k] % 22)
                };
                row[1 + k * 4..5 + k * 4].copy_from_slice(&size.to_le_bytes());
            }
            let start = match j % 9 {
                0 => u32::MAX,
                1 => u32::from(tag),
                _ => 1,
            };
            let row = &row[..if j % 4 == 0 { j % 80 } else { 80 }];
            let mut span = [0; 4];
            compare!(
                (row, start),
                sc_decode(row, start, &mut span).unwrap().then_some(span),
                decode(row, start)
            );

            let mut key = [tag; 1025];
            if j & 16 != 0 {
                key[..RESERVED_PREFIX.len()].copy_from_slice(RESERVED_PREFIX);
            }
            let key = &key[..match j % 6 {
                0 => 0,
                1 => 1024,
                2 => 1025,
                _ => j % 65,
            }];
            let mut packet = Vec::new();
            bytes(&mut packet, key);
            let op = if j & 128 == 0 {
                bytes(&mut packet, t);
                Operation::Put(key.to_vec(), t.to_vec())
            } else {
                packet.extend(u32::MAX.to_le_bytes());
                Operation::Delete(key.to_vec())
            };
            let mut expected = match Batch::new([op]) {
                Ok(_) => 0,
                Err(Refusal::KeyOutOfBounds { .. }) => 1,
                Err(Refusal::ReservedKey) => 2,
                other => panic!("{other:?}"),
            };
            if j % 7 == 0 {
                packet.pop();
                expected = 3;
            }
            let mut reg = [0; 2];
            let mut leases = [0; 10];
            let mut db = [0; 2048];
            let token = sc_open(&mut reg, &mut leases, &mut db, 1).unwrap();
            let status = sc_commit(
                &mut reg,
                &leases,
                &mut db,
                token,
                &packet,
                &mut [0; 2048],
                &mut [0; 2048],
                &mut [0; 2],
            )
            .unwrap();
            compare!(&packet, status, expected);
            count += 1;
        }
    }
    println!(
        r#"{{"seed":{seed},"cases_per_entry":{count},"entries":["step","preview","difference","display","refusal","reply","visitor tape","commit packet"]}}"#
    );
}
