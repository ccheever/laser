use crate::{ffi, rng};
use exact_collection_api::*;

// Prefix decoders also expose the unconsumed suffix on failure. Start from
// legal empty records, frame headers and arbitrary byte strings. Compare
// re-encoded bytes too, independently of the checked packet driver.
fn exercise<T>(
    kind: u32,
    read: fn(&mut &[u8]) -> Result<T, Invalid>,
    write: fn(&T, &mut Vec<u8>) -> Result<(), Invalid>,
) {
    let mut seed = 0x9ca5c3d72985c76b ^ kind as u64;
    let mut base = [0u8; 144];
    let row = match kind {
        6 => Some(0),
        9 => Some(1),
        10 => {
            base[8] = 16;
            Some(9)
        }
        26 => Some(16),
        27 | 30 => Some(20),
        31 => Some(21),
        _ => None,
    };
    if let Some(at) = row {
        base[at + 11] = 4;
    }
    if kind == 43 {
        base[11] = 2;
        base[12] = 7;
        base[33] = 5;
        base[37] = 5;
        base[38..43].copy_from_slice(b"a\n\0bc");
    }
    let mut scratch = base.as_slice();
    let mut expected = Vec::new();
    let sample = read(&mut scratch).unwrap_or_else(|e| panic!("kind {kind} seed {e:?}"));
    write(&sample, &mut expected).unwrap();
    let width = expected.len();
    let mut dst = [0u8; 144];
    let mut h = [0; 1536];
    let mut count = 0;
    let mut ok = 0;
    for i in 0..1_000_000 {
        let mut data = base;
        let n = rng(&mut seed) as usize;
        let pos = n % width;
        let len = match i % 10 {
            0 => {
                data[0] = (i / 10) as u8;
                width
            }
            1 => n % (width + 1),
            2 => {
                data[pos..pos + 4].fill(0xff);
                width
            }
            3 => {
                data[pos..pos + 4].copy_from_slice(&rng(&mut seed).to_be_bytes());
                width
            }
            4 => {
                data[pos] = n as u8 % 8;
                64.max(width)
            }
            5 => {
                data[pos] = 0x80;
                width
            }
            6 => {
                for b in &mut data[..64] {
                    *b = rng(&mut seed) as u8;
                }
                n % 65
            }
            7 => {
                data[pos..pos + 8].copy_from_slice(&seed.to_le_bytes());
                width + 8
            }
            8 => {
                data[pos] = 1 << ((n >> 7) % 8);
                width + 1
            }
            _ => {
                data[pos] = rng(&mut seed) as u8;
                width
            }
        };
        let input = &data[..len];
        let mut bytes = input;
        let rust = read(&mut bytes);
        let v = ffi::ca_wire_read(kind, input, &mut h)
            .unwrap_or_else(|e| panic!("{kind} {input:?} {e:?}"));
        assert_eq!(h[2] as usize, len - bytes.len(), "cursor {kind} {input:?}");
        match rust {
            Err(e) => assert_eq!(h[1], e as u64 + 1, "read {kind} {input:?}"),
            Ok(item) => {
                ok += 1;
                assert_eq!(h[1], 0, "read {kind} {input:?}");
                expected.clear();
                write(&item, &mut expected).unwrap();
                dst.fill(0xcc);
                let result = ffi::ca_wire_write(kind, &h, v, &mut dst)
                    .unwrap_or_else(|e| panic!("{kind} {input:?} {e:?}"));
                assert_eq!(
                    result,
                    (expected.len() as u64) << 32,
                    "write {kind} {input:?}"
                );
                assert_eq!(expected, &dst[..expected.len()], "write {kind} {input:?}");
            }
        }
        count += 1;
    }
    assert!(ok > 0 && ok < count);
    println!("{count} typed inputs kind {kind} accepted {ok}");
}
fn wire<T: Wire>(kind: u32) {
    exercise(kind, T::read, T::write);
}
pub fn run() {
    wire::<Value>(1);
    wire::<Position>(2);
    wire::<Cut>(3);
    wire::<Span>(4);
    wire::<Ticket>(5);
    wire::<Row>(6);
    wire::<Page>(7);
    wire::<Mark>(8);
    wire::<DeltaEdit>(9);
    wire::<Delta>(10);
    wire::<Advance>(11);
    wire::<SourceState>(12);
    wire::<Batch>(13);
    wire::<Identity>(14);
    wire::<Located>(15);
    wire::<Anchor>(16);
    wire::<Demand>(17);
    wire::<Counts>(18);
    wire::<Ack>(19);
    wire::<Size>(20);
    wire::<DemandSize>(21);
    wire::<Refusal>(22);
    wire::<ApplyReply>(23);
    wire::<Resume>(24);
    wire::<Edge>(25);
    wire::<Presented>(26);
    wire::<Insert>(27);
    wire::<Delete>(28);
    wire::<Move>(29);
    wire::<Update>(30);
    wire::<Edit>(31);
    wire::<Changes>(32);
    wire::<Receipt>(33);
    wire::<Durability>(34);
    wire::<Coverage>(35);
    wire::<EdgeState>(36);
    wire::<u8>(37);
    wire::<u32>(38);
    wire::<u64>(39);
    wire::<f64>(40);
    wire::<bool>(41);
    wire::<String>(42);
    wire::<i64>(39);
    exercise(43, APART.unwrap().decode, |(row, sums), out| {
        (APART.unwrap().encode)(row, sums, out)
    });
}
