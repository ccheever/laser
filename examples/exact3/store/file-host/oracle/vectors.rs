#![allow(dead_code)]
use exact_store_api::{Batch, Durability, Operation, Refusal};
use exact_store_file_host as host;
use exact_store_web::Options;
use std::io::{self, BufRead};

mod pool {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/pool.rs"));
}
mod debt {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/debt.rs"));

    fn some(n: u64) -> Option<u64> {
        (n > 0).then_some(n)
    }

    pub fn transition(v: &[u64]) {
        use ServiceSeed::*;
        let seeds = [
            None,
            DebtGate,
            NoNeed,
            UnlimitedJumps,
            OnePerCommit,
            PreviousCharge,
            FlushOnly,
            UncappedRewrite,
            EightCalls,
            NoCharge,
            NoSpaceBound,
            FloorAtIdleOnly,
            DeadlineInSlices,
            FloorEverySlice,
            UnlinkSynced,
            FifthUnlinked,
            IdleKeepsUnlinked,
            EagerLogFreeze,
        ];
        assert_eq!(v.len(), 22);
        let mut s = Service {
            owed: v[0],
            fraction: v[1],
            rewrite_priced: v[2] != 0,
            jumped: (v[3] as u32).into(),
            need: [v[4] != 0, v[5] != 0],
            extent: [some(v[6]), some(v[7])].into(),
            space: v[8] != 0,
            waits: (v[9] != 0).into(),
            held: (v[10] as u32).into(),
            seed: seeds[v[11] as usize],
        };
        let r = Request {
            bytes: v[13],
            entries: v[14],
        };
        let flag = v[15] != 0;
        let mut answer = 1;
        match v[12] {
            1 => s.wait_for_extent(&r, flag),
            2 => s.refused(&r),
            3 => s.committed(
                &r,
                v[16] != 0,
                v[17] != 0,
                some(v[18]),
                (v[19], v[20] != 0),
                v[21],
            ),
            4 => s.sliced(flag, v[16] != 0),
            5 => answer = s.jump(flag) as u64,
            op => panic!("unexpected service op {op}"),
        }
        let e = s.extent.get();
        super::row(
            "service",
            v,
            &[
                answer,
                s.owed,
                s.fraction,
                s.rewrite_priced as u64,
                s.jumped.get() as u64,
                s.need[0] as u64,
                s.need[1] as u64,
                e[0].unwrap_or(0),
                e[1].unwrap_or(0),
                s.space as u64,
                s.waits.get() as u64,
                s.held.get() as u64,
                s.seed as u64,
                s.extent_wait().unwrap_or(0),
                s.needs_room() as u64,
                s.serving() as u64,
            ],
        );
    }
}

include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/examples/held_inputs.rs"
));

fn row(name: &str, input: &[u64], answer: &[u64]) {
    print!("{name}");
    for n in input.iter().chain(answer) {
        print!(" {n}");
    }
    println!();
}

fn admission(v: &[u64]) {
    assert_eq!(v.len(), 9);
    let r = debt::Request {
        bytes: v[0],
        entries: v[1],
    };
    let opts = Options {
        replay_bytes: v[5],
        replay_entries: v[6],
        backpressure_bytes: v[7],
        ..Options::default()
    };
    let mode = [Durability::Strict, Durability::Relaxed][v[8] as usize];
    let status = match r.admit((v[2], v[3], v[4]), &opts, mode) {
        Ok(()) => 0,
        Err(Refusal::BatchOutOfBounds) => 3,
        Err(Refusal::Busy) => 5,
        other => panic!("{other:?}"),
    };
    row("admit", v, &[status]);
}

fn batch(b: Batch) {
    let r = debt::Request::measure(&b);
    let mut lengths = vec![];
    for (k, v) in b.entries() {
        lengths.extend([k.len() as u64, v.map_or(0, <[u8]>::len) as u64]);
    }
    row("measure", &[r.bytes, r.entries], &lengths);
    row("record", &[r.bytes, r.entries], &[r.record()]);
}

fn next(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}

fn boundaries() {
    let m = u64::MAX;
    let max = debt::MAX_RECORD;
    for n in [0, 1, max - 1, max, max + 1, m] {
        let opts = Options {
            replay_bytes: n,
            ..Options::default()
        };
        row("options", &[n], &[debt::native_options(opts).replay_bytes]);
    }
    for (i, n) in [
        pool::UNIT as u64,
        max,
        debt::LIGHT_RECORD,
        debt::REPLAY_BYTES,
        debt::SLICE_RECORDS,
        debt::CALL_UNITS,
        debt::FILL_WAITS as u64,
        debt::JUMPS as u64,
        debt::LIGHT_BYTES,
    ]
    .into_iter()
    .enumerate()
    {
        row("constant", &[1 + i as u64], &[n]);
    }
    for (b, e) in [
        (0, 1),
        (3, 0),
        (4, 0),
        (6, 32),
        (12, 1),
        (13, 1),
        (65536, 32),
        (65537, 32),
        (65536, 33),
        (4128760, 1),
        (4128770, 1),
        (4128771, 1),
        (4194310, 1),
        (4194311, 1),
        (m, m),
        (m, 0),
    ] {
        let r = debt::Request {
            bytes: b,
            entries: e,
        };
        row("record", &[b, e], &[r.record()]);
        for mode in 0..2 {
            for (held, limit) in [
                (0, 0),
                (0, 1),
                (1, 1),
                (0, max),
                (1, max),
                (m - 1, m),
                (m - 1, m - 1),
            ] {
                admission(&[b, e, held, 0, 0, limit, m, m, mode]);
            }
        }
    }
    // Largest bulk request after reserving a light edit. Make each
    // bound tight independently and on either side of replay room.
    let bytes = max - debt::LIGHT_RECORD - 26;
    for pressure in [139586, 139587, 139600] {
        admission(&[65537, 1, 0, 0, 0, max, m, pressure, 1]);
    }
    for delta in 0..=2 {
        for n in [bytes - 1, bytes, bytes + 1] {
            admission(&[n, 1, 0, 0, 0, max, 32 + delta, m, 0]);
            admission(&[n, 1, delta, 0, 0, max, 33, m, 1]);
        }
        admission(&[13, 1, max - 40 + delta, 0, 0, 1, m, m, 1]);
        admission(&[13, 1, 0, m - 1, 0, max, m - delta, m, 1]);
        admission(&[13, 1, 0, 0, m - 1, max, m, m - delta, 0]);
    }
    // Exactly on either side of the first and second tear boundaries.
    for record in [4087u64, 4088, 4089, 8176, 8177] {
        for mode in 0..2 {
            let extent = record + 8 * record.div_ceil(4088) + (1 - mode) * 4095;
            for budget in [extent - 1, extent, extent + 1] {
                for used in [0, 1] {
                    admission(&[record - 26, 1, 0, 0, used, max, 1, budget, mode]);
                }
            }
        }
    }
    for entries in [0, 1, 2] {
        for bound in [0, 1, 2] {
            admission(&[13, 1, 0, entries, 0, max, bound, m, 1]);
        }
    }
    for n in [0, 1, 32, 100, 200, 350] {
        batch(Batch::new((0..n).map(|k| mixed(k, 0))).unwrap());
    }
    batch(Batch::new([mixed(8, 0), mixed(8, 1), Operation::Delete(vec![42])]).unwrap());
    for i in [4083, 900000, 3300000, 4050000] {
        batch(Batch::new([Operation::Put(vec![1], vec![0; i])]).unwrap());
    }
}

fn generated() {
    let mut seed = 0x1_27e9_6d5a_u64;
    for i in 0..256 {
        let b = next(&mut seed) % 4_200_000;
        let e = next(&mut seed) % 100;
        admission(&[
            b,
            e,
            next(&mut seed) % 4_000_000,
            next(&mut seed) % 24576,
            next(&mut seed) % 8_000_000,
            4194304,
            24576,
            8388608,
            i % 2,
        ]);
        let filled = [0, 1, 3, 524287, 524288, 524289, u64::MAX, next(&mut seed)][i as usize % 8];
        let calls = [0, 2, 8, 40, 1 << 60][i as usize % 5];
        let room = [0, 3000000, 1 << 62, next(&mut seed)][i as usize % 4];
        let state = [
            i % 13,
            next(&mut seed) % (1 << 32),
            0,
            8,
            1,
            1,
            255,
            99,
            1,
            1,
            4,
            i % 18,
        ];
        let r = if i % 5 == 0 { 13 } else { b.max(1000) };
        let mut v = state.to_vec();
        v.extend([3, r, 1, 0, 1, (i / 3) % 2, filled, calls, (i / 5) % 2, room]);
        debt::transition(&v);
    }
    // Same refused request and exhausted jump credit under every service seed.
    for seed in 0..18 {
        for op in [2, 3, 5] {
            debt::transition(&[
                5, 27, 0, 8, 0, 0, 0, 0, 0, 0, 0, seed, op, 13, 1, 1, 1, 0, 1048576, 19, 1, 0,
            ]);
        }
    }
    for op in 1..=5 {
        for bits in 0u64..32 {
            let a = bits & 1;
            let b = (bits >> 1) & 1;
            let c = (bits >> 2) & 1;
            let d = (bits >> 3) & 1;
            let f = (bits >> 4) & 1;
            debt::transition(&[
                a,
                4294967295,
                b,
                7 + c,
                d,
                f,
                52 * d,
                87 * f,
                c,
                d,
                3,
                0,
                op,
                13 + 100000 * b,
                1,
                f,
                a,
                c,
                4089,
                7,
                b,
                123456,
            ]);
        }
    }
    // A jump with no outstanding work can eventually roll over. A queued
    // request at the same count must keep the counter and refuse the jump.
    let limit = u32::MAX as u64;
    for wait in [0, 1] {
        let mut v = vec![0, 0, 0, limit, 0, 0, 0, 0, 0, 0, 0, 0];
        v.extend([5, 0, 0, wait, 0, 0, 0, 0, 0, 0]);
        debt::transition(&v);
    }
    // A rewrite-priced slice retains the mark until the last owed call.
    for owed in [1, 2] {
        for split in [0, 1] {
            let mut v = vec![owed, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0];
            v.extend([4, 0, 0, 1, split, 0, 0, 0, 0, 0]);
            debt::transition(&v);
        }
    }
    // Owed calls can roll on the whole charge or the fractional carry.
    for seed in [0, 4, 7] {
        for calls in [0, u64::MAX] {
            let mut v = vec![u64::MAX, limit, 0, 0, 0, 0, 0, 0, 0, 0, 0, seed];
            v.extend([3, 13, 1, 0, 1, 0, 0, calls, 1, 0]);
            debt::transition(&v);
        }
    }
    let mut v = vec![u64::MAX, limit, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    v.extend([3, 13, 1, 0, 1, 0, 1000, 0, 0, 0]);
    debt::transition(&v);
}

fn main() {
    let _host = host::Directory::default();
    println!("unit {}", pool::UNIT);
    for (bytes, entries) in held_inputs().chain([(0, 0), (u64::MAX, 0), (0, u64::MAX)]) {
        let light = debt::Request { bytes, entries }.light();
        println!("light {bytes} {entries} {}", u8::from(light));
    }
    boundaries();
    generated();
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let (name, input) = line.split_once(' ').unwrap();
        let v: Vec<u64> = input
            .split_whitespace()
            .map(|x| x.parse().unwrap())
            .collect();
        match name {
            "admit" => admission(&v),
            "service" => debt::transition(&v),
            _ => panic!("unknown trace {name}"),
        }
    }
}
