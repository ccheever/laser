#[allow(dead_code)]
mod generate {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/generate.rs"));
    pub fn picks(seed: u64) {
        let mut g = Generator {
            state: seed,
            keys: vec![],
        };
        for width in [256, 255, 277, 21, 8, 4, 3, 32, 1, 5, 6, 10, 2] {
            let state = g.state;
            println!("pick {state} {width} {}", g.pick(width));
        }
    }
}

use exact_store_api::{Bound, Durability, Operation};
use generate::{Generator, Step};

fn bytes(v: &mut Vec<u8>, b: &[u8]) {
    v.extend(u32::try_from(b.len()).unwrap().to_le_bytes());
    v.extend(b);
}
fn encode(step: Step<'_>, v: &mut Vec<u8>) {
    v.clear();
    v.resize(7, 0);
    match step {
        Step::Space => v[0] = 5,
        Step::Maintain => v[0] = 6,
        Step::Get(b) => {
            v[0] = 2;
            bytes(v, b);
        }
        Step::Many(keys) => {
            v[0] = 3;
            for k in keys {
                bytes(v, k);
            }
        }
        Step::Range(r, stop) => {
            v[0] = 4;
            for (i, b) in [r.lo, r.hi].into_iter().enumerate() {
                match b {
                    Bound::Unbounded => (),
                    Bound::Included(k) => {
                        v[2 + i] = 1;
                        bytes(v, k);
                    }
                    Bound::Excluded(k) => {
                        v[2 + i] = 2;
                        bytes(v, k);
                    }
                }
            }
            v[4] = u8::try_from(r.limit).unwrap();
            v[5] = r.reverse as u8;
            if stop != usize::MAX {
                v[6] = u8::try_from(stop).unwrap();
            }
        }
        step => {
            let ops = match step {
                Step::Commit(ops, d) => {
                    v[0] = 1;
                    v[1] = (d == Durability::Relaxed) as u8;
                    ops
                }
                Step::Takeover(ops) => {
                    v[0] = 7;
                    ops
                }
                _ => unreachable!(),
            };
            for op in ops {
                match op {
                    Operation::Put(k, b) => {
                        bytes(v, &k);
                        bytes(v, &b);
                    }
                    Operation::Delete(k) => {
                        bytes(v, &k);
                        v.extend(u32::MAX.to_le_bytes());
                    }
                }
            }
        }
    }
}

fn main() {
    use exact_store_api::{Refusal::*, StoreKind};
    let reason = "snapshot ☃";
    for (tag, detail, recorded, why, error) in [
        (1, 1025, 0, "", KeyOutOfBounds { bytes: 1025 }),
        (2, 0, 0, "", ReservedKey),
        (3, 0, 0, "", BatchOutOfBounds),
        (
            4,
            42,
            u64::MAX,
            "",
            Superseded {
                requested: 42,
                recorded: u64::MAX,
            },
        ),
        (5, 0, 0, "", Busy),
        (6, 0, 0, "", Full),
        (7, 0, 0, reason, HostFailure(reason.into())),
        (8, 0, 0, reason, AccessDenied(reason.into())),
        (9, 0, 0, "", NotAByteStore),
        (10, 9, 0, "", UnsupportedFormat { version: 9 }),
        (
            11,
            0,
            0,
            "",
            DifferentStoreKind {
                found: StoreKind::NumberedFiles,
            },
        ),
        (
            11,
            1,
            0,
            "",
            DifferentStoreKind {
                found: StoreKind::NativeFileDirectory,
            },
        ),
        (
            11,
            2,
            0,
            "",
            DifferentStoreKind {
                found: StoreKind::Sqlite,
            },
        ),
        (12, 0, 0, "", DifferentPartition),
        (13, 0, 0, reason, CannotRecover(reason.into())),
    ] {
        let hex = |text: &str| {
            text.as_bytes()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
        };
        println!(
            "refusal {tag} {detail} {recorded} x{} {}",
            hex(why),
            hex(&error.to_string())
        );
    }

    exact_store_conformance::drive(
        &exact_store_memory::Directories::default(),
        std::path::Path::new("reference"),
        1,
        400,
    )
    .unwrap();
    for seed in [0, 1, 2, 3, 199, u64::MAX] {
        generate::picks(seed);
    }
    let mut v = Vec::new();
    for seed in (0..200).chain([u64::MAX, 0x6a09e667f3bcc909]) {
        let mut g = Generator::new(seed);
        let mut h = 0xcbf29ce484222325u64;
        for i in 0..400 {
            encode(g.next(i), &mut v);
            for b in &v {
                h = (h ^ u64::from(*b)).wrapping_mul(0x100000001b3);
            }
            if [0, 1, 7, 31, 63, 399].contains(&i) {
                println!("schedule {seed} {i} {} {h}", v.len());
            }
        }
    }
}
