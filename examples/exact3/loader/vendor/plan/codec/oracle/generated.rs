// One static backing allocation for both borrowed entry points. The
// generator and the unmodified Rust oracle do not use K's descriptors.
include!(env!("CODEC_BINDINGS"));
use exact_plan::{builder::PlanBuilder, table_id, CodeError, Plan, PlanError};
use std::sync::OnceLock;
include!(env!("PLAN_LABELS"));
include!(env!("FIELD_NAMES"));

const CORE: u128 = table_id::CORE_MASK;
const ALL: u128 = table_id::ALL_MASK;
const N: u32 = 1_000_000;
static CASES: OnceLock<Vec<u8>> = OnceLock::new();

fn string(b: &mut Vec<u8>, s: &[u8]) {
    b.extend((s.len() as u32).to_le_bytes());
    b.extend(s);
}

fn corpus() -> Vec<u8> {
    let mut state = 0x7271_62ea_0d8c_0cb5_u64;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        state >> 32
    };
    let sample = PlanBuilder::new(1, 2).finish().unwrap().encode();
    assert_eq!(&sample[24..29], &[0, 0, 0, 0, 128]);
    let body = &sample[37..];
    let mut builder = PlanBuilder::new(1, 2);
    let number = builder.primitive(exact_plan::TypeKind::Number);
    let refresh = builder.source("refresh", &[number], number);
    let mut plan = builder.finish().unwrap();
    plan.snapshot_entry = "snapshot".into();
    plan.snapshot_refresh = Some(refresh);
    plan.validate().unwrap();
    let snapshot = plan.encode();
    assert_eq!(&snapshot[24..28], &[0; 4]);
    let labels: &[&[u8]] = &[
        b"",
        b"\x00",
        b"\t\r\n",
        b"\x7f",
        b"gui",
        b"terminal",
        b"snapshot",
        b"\xc0\x80",
        b"\xff",
        b"\xed\xa0\x80",
        b"line\nbreak",
        "終".as_bytes(),
        "🦀".as_bytes(),
    ];
    let mut cases = Vec::new();
    let mut b = Vec::new();
    for i in 0..N {
        b.clear();
        b.extend(&sample[..16]);
        b.extend(((next() << 32) | u64::from(i)).to_le_bytes());
        let index = || i as usize % 256;
        let label = labels[next() as usize % labels.len()];
        string(&mut b, if i % 7 == 0 { label } else { b"" });
        match i % 16 {
            0 => {
                b.extend([0, 0, 0]);
                b.truncate(next() as usize % 32);
            }
            1 => {
                b.extend([0, 0, 0]);
                b[next() as usize % 16] ^= 1 << (next() % 8);
            }
            2 => {
                b.push((i >> 4) as u8);
                b.extend((0..next() % 40).map(|_| next() as u8));
            }
            3 => {
                b.extend([0, (i >> 4) as u8]);
                b.extend((next() as u32).to_le_bytes());
                b.extend(label);
            }
            4 => {
                b.extend([0, 1]);
                b.extend(((next() % 5) as u32).to_le_bytes());
                for _ in 0..next() % 5 {
                    string(&mut b, labels[next() as usize % labels.len()]);
                }
                b.extend(&body[1..]);
            }
            5 => {
                b.extend([0, 0, 1]);
                let count = [0, 1, 2, 255, 0xffffff][next() as usize % 5];
                b.extend((count | ((i >> 4) << 24)).to_le_bytes());
                b.extend((0..next() % 48).map(|_| next() as u8));
            }
            6 => {
                b.push(64);
                let id = (i >> 4) as u8;
                b.extend((1u128 << (id % 128)).to_le_bytes());
                b.extend([1, id]);
                b.extend((table_id::table_digest(id) ^ (next() & 1)).to_le_bytes());
                b.extend([0, 1, 1, 0, 0, id]);
                b.extend(label);
            }
            7 => {
                b.push(0);
                let start = b.len();
                b.extend(body);
                b[start + next() as usize % body.len()] ^= 1 << (next() % 8);
            }
            8 => {
                b.push(0);
                b.extend(&body[..next() as usize % body.len()]);
            }
            9 => {
                if i % 3 == 0 {
                    b.push(8);
                    string(&mut b, b"snapshot");
                    b.extend(body);
                } else {
                    b.extend(&snapshot[28..]);
                }
            }
            10 => {
                b.push(16);
                string(&mut b, b"terminal");
                b.extend(body);
            }
            11 => {
                b.push(16);
                string(&mut b, label);
                b.extend(body);
            }
            12 => {
                b.extend([0, 0, 2]);
                let id = (next() % 60) as u8;
                b.extend([1, 0, 0, id, 1, 0, 0, (next() % 61) as u8]);
                b.extend(label);
            }
            13 => {
                b.extend([0, 6]);
                string(&mut b, &[(i >> 4) as u8]);
                string(&mut b, label);
                b.extend(&body[1..]);
            }
            14 => {
                b.push(128);
                b.extend(next().to_le_bytes());
                b.extend(body);
                b.extend((0..next() % 4).map(|_| next() as u8));
            }
            _ => {
                b.extend([0, 1]);
                b.extend(1u32.to_le_bytes());
                string(&mut b, &[index() as u8, (i >> 4) as u8]);
                b.extend(&body[1..]);
            }
        }
        cases.extend(u16::try_from(b.len()).unwrap().to_le_bytes());
        cases.extend(&b);
    }
    cases
}

fn table(id: u64) -> &'static str {
    match id {
        4294967295 => "header",
        4294967294 => "directory",
        _ => table_id::name(id as u8),
    }
}

fn matches(data: &[u8], e: &PlanError, tag: u32, w: [u64; 10]) -> bool {
    let (a, l) = project_error(e);
    if u64::from(tag) != a[0] {
        return false;
    }
    if tag == 5 {
        let start = w[3] as u32 as usize;
        let size = (w[3] >> 32) as usize;
        let plan = if size == 0 {
            b"gui".as_slice()
        } else {
            &data[start..start + size]
        };
        return l[0].as_bytes() == plan && w[4] == u64::from(l[1] == "terminal");
    }
    if w[3..5] != a[2..4] || w[5] != a[5] || w[6] != a[6] || w[8] != a[7] {
        return false;
    }
    if matches!(tag, 3 | 14 | 15 | 19..=31 | 34 | 35) && w[1] != a[1] {
        return false;
    }
    if !l[0].is_empty() && table(w[0]) != l[0] {
        return false;
    }
    if !l[1].is_empty() && field_name(l[0], w[2]) != Some(l[1]) {
        return false;
    }
    if tag == 29 && w[2] != a[4] {
        return false;
    }
    if !l[2].is_empty() {
        let name = if w[5] == 6 {
            "Stdlib"
        } else if w[7] == 60 {
            "strings"
        } else {
            table(w[7])
        };
        if name != l[2] {
            return false;
        }
    }
    true
}

fn main() {
    let mut remaining = CASES.get_or_init(corpus).as_slice();
    let mut scratch = [0u32; 1024];
    let mut successes = [0u32; 7];
    let mut refusals = [0u32; 7];
    let mut index = 0;
    while !remaining.is_empty() {
        let n = u16::from_le_bytes(remaining[..2].try_into().unwrap()) as usize;
        let data = &remaining[2..2 + n];
        remaining = &remaining[2 + n..];
        let key = if index % 19 == 0 {
            ""
        } else if index % 11 == 0 {
            "other"
        } else {
            "snapshot"
        };
        for op in 0..7 {
            let (answer, mask, mode, lent) = match op {
                0 => (Plan::decode(data), ALL, 0, false),
                1 => (Plan::decode_static(data), ALL, 0, true),
                2 => (Plan::decode_admitted::<CORE>(data), CORE, 0, false),
                3 => (Plan::decode_admitted_static::<CORE>(data), CORE, 0, true),
                4 => (Plan::decode_terminal(data), ALL, 1, false),
                5 => (Plan::decode_terminal_admitted::<CORE>(data), CORE, 1, false),
                _ => (Plan::decode_snapshot(data, key), ALL, 2, false),
            };
            let mut out = [0u64; 10];
            let entry = if mode == 2 { key.as_bytes() } else { b"" };
            let tag = ffi::plan_codec_probe(
                data,
                mask as u64,
                (mask >> 64) as u64,
                mode,
                entry,
                lent,
                &mut scratch,
                &mut out,
            )
            .unwrap();
            let same = match &answer {
                Ok(plan) => {
                    successes[op] += 1;
                    tag == 0 && out[9] == n as u64 && plan.encode() == data
                }
                Err(e) => {
                    refusals[op] += 1;
                    matches(data, e, tag, out)
                }
            };
            assert!(
                same,
                "first difference at {index} op {op} input {data:02x?} Rust {:?} K {tag} {out:?}",
                answer.err()
            );
        }
        index += 1;
    }
    for op in 0..7 {
        assert_eq!(successes[op] + refusals[op], N);
        assert!(successes[op] > 0 && refusals[op] > 0);
        println!("{op} {} {}", successes[op], refusals[op]);
    }
}
