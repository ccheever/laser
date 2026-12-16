include!(concat!(env!("K_ABI"), "/wire.rs"));
use exact_engine_wire::*;
fn main() {
    let b = DecodeBudget::default();
    if measure(|k| {
        let mut count = 0;
        for i in 0..1_000_000usize {
            let n = black_box(i % 10000);
            let rem = black_box(i % 257);
            let ok = if k {
                ffi::wire_check(3, n as u64, rem as u64, b.max_alloc_bytes as u64)
                    .unwrap()
                    .code
                    == 0
            } else {
                b.check_alloc(n, rem).is_ok()
            };
            count += ok as u64;
        }
        count
    }) {
        return;
    }
    progress();
    frames();
    let mut seed = 719u64;
    let mut checked = 0;
    let mut compare = |b: &DecodeBudget, n: usize, rem: usize| {
        let r = ffi::wire_check(3, n as u64, rem as u64, b.max_alloc_bytes as u64).unwrap();
        match b.check_alloc(n, rem) {
            Ok(()) => assert_eq!(r.code, 0),
            Err(e) => assert_eq!(
                (r.code, r.value, r.limit),
                (3, e.value as u64, e.limit as u64),
                "n={n}, remaining={rem}, max_alloc_bytes={}", b.max_alloc_bytes
            ),
        }
        checked += 1;
    };
    for i in 0..10000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let rem = [0, 1, 64, usize::MAX, (seed >> 32) as usize % 10000][i % 5];
        let n = [64, 4096, 1 << 30, usize::MAX, seed as usize % 500000][i / 5 % 5];
        compare(&b, n, rem);
    }
    let wide = DecodeBudget { max_alloc_bytes: usize::MAX, ..b };
    let last = usize::MAX / 64;
    for rem in [last - 1, last, last + 1] {
        for n in [last * 64, last * 64 + 1, usize::MAX - 10, usize::MAX] {
            compare(&wide, n, rem);
        }
    }
    println!("{checked} allocation checks matched");
}
include!(concat!(
    env!("EXACT3_DIR"),
    "/engine/wire/oracle/measure.rs"
));

fn progress() {
    let mut seed = 711u64;
    for preset in 0..3 {
        let mut t = match preset {
            1 => CumulativeBudget::sandboxed_widget(),
            2 => CumulativeBudget::first_party_remote(),
            _ => DecodeBudget::default().track(),
        };
        let mut ops = vec![];
        let mut expected = vec![];
        let mut bytes = 0;
        let mut depth = 0usize;
        for _ in 0..10000 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let f = [1, 3, 4, 5, 6, 7][(seed >> 32) as usize % 6];
            let n = [0, 1, 64, 1024, 16385, usize::MAX, seed as usize % 2048]
                [(seed >> 24) as usize % 7];
            let rem = seed as usize % 1024;
            ops.extend([f, n as u64, rem as u64]);
            let r = match f {
                1 => t.charge_bytes(n).map(|_| bytes += n),
                3 => t.charge_alloc(n, rem),
                4 => t.charge_items(n, rem),
                5 => t.enter_depth().map(|_| depth += 1),
                6 => t.charge_string(n, rem),
                _ => {
                    t.exit_depth();
                    depth = depth.saturating_sub(1);
                    Ok(())
                }
            };
            let mut err = [0; 3];
            if let Err(e) = r {
                let id = [
                    "",
                    "max_bytes",
                    "max_text",
                    "max_alloc_bytes",
                    "max_items",
                    "max_depth",
                    "max_strings_bytes",
                ]
                .iter()
                .position(|x| *x == e.field)
                .unwrap();
                err = [id as u64, e.value as u64, e.limit as u64];
            }
            expected.extend(err);
            expected.extend(
                [
                    t.alloc_used(),
                    t.items_used(),
                    t.strings_used(),
                    bytes,
                    depth,
                ]
                .map(|x| x as u64),
            );
        }
        let mut got = vec![0; expected.len()];
        assert_eq!(ffi::wire_trace(preset, &ops, &mut got), Ok(10000));
        for (a, b) in expected.chunks(8).zip(got.chunks(8)) {
            assert_eq!(a, b)
        }
    }
    println!("30000 charge, refusal and retry snapshots matched");
}

fn error(e: WireError) -> (u32, u64, u64) {
    match e {
        WireError::Budget(b) => (
            match b.field {
                "max_bytes" => 1,
                "max_text" => 2,
                "max_alloc_bytes" => 3,
                _ => panic!(),
            },
            b.value as u64,
            b.limit as u64,
        ),
        WireError::VersionDisagreement { expected, got } => (7, got as _, expected as _),
        WireError::Truncated => (8, 0, 0),
        WireError::TrailingBytes { remaining } => (9, remaining as _, 0),
        WireError::UnknownMessage(id) => (10, id as _, 0),
        WireError::InvalidBool(x) => (12, x as _, 0),
        WireError::InvalidUtf8 => (13, 0, 0),
        WireError::UnknownVariant { .. } => panic!(),
    }
}
fn frames() {
    let b = DecodeBudget::default();
    let limits = ffi::WireLimits {
        bytes: b.max_bytes as _,
        text: b.max_text as _,
        alloc: b.max_alloc_bytes as _,
        items: b.max_items as _,
        depth: b.max_depth as _,
    };
    let mut seed = 94u64;
    let mut variants = 0;
    for group in 0..4 {
        for n in 0..=255u8 {
            variants += 1;
            let r = ffi::wire_variant(group, n.into()).unwrap();
            let exp = match group {
                0 => DeliveryVerdictTag::decode(n).map(|e| e as u8),
                1 => EffectClassTag::decode(n).map(|e| e as u8),
                2 => OwnerLife::decode(n).map(|e| e as u8),
                _ => StrictStateTag::decode(n).map(|e| e as u8),
            };
            assert_eq!(r.value, n as u64);
            if let Err(WireError::UnknownVariant { enum_name, value }) = exp {
                assert_eq!((r.code, r.limit, value), (11, group as u64, n));
                assert_eq!(
                    enum_name,
                    [
                        "DeliveryVerdictTag",
                        "EffectClassTag",
                        "OwnerLife",
                        "StrictStateTag"
                    ][group as usize]
                );
            } else {
                assert_eq!(r.code, 0);
                assert_eq!(exp, Ok(n))
            }
        }
    }
    let env = Envelope {
        version: VERSION,
        correlation: 123,
        grant_id: 456,
        stream_id: 789,
        seq: 1,
        account_partition_epoch: 2,
        shape_id: 7,
        ordering_key: "notes".into(),
        payload: vec![1, 2, 3, 255],
    };
    let grant = Message::GrantCredit(GrantCredit {
        stream_id: 789,
        add_items: 8,
        add_bytes: 4096,
    });
    std::fs::write("env.bin", env.encode().unwrap()).unwrap();
    std::fs::write("msg.bin", grant.encode().unwrap()).unwrap();
    assert_eq!(
        PAGE_MODULE,
        std::fs::read_to_string("../generator/wire.mjs").unwrap()
    );
    let mut cases = 0;
    for i in 0..2_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let x = seed;
        let y = x.rotate_left(19);
        let z = y as u32;
        let s = format!("aé😀{x}");
        let v = x.to_be_bytes().to_vec();
        let ok = x & 8 != 0;
        let id = i % 8;
        let bytes = match id {
            0 => Envelope {
                correlation: x,
                grant_id: y,
                ordering_key: s,
                payload: v,
                ..env.clone()
            }
            .encode(),
            1 => Message::StreamDeltaMsg(StreamDeltaMsg {
                seq: x,
                ordering_key: s,
                shape_id: z,
                account_partition_epoch: y,
                payload: v,
            })
            .encode(),
            2 => Message::GrantCredit(GrantCredit {
                stream_id: x,
                add_items: z,
                add_bytes: x as _,
            })
            .encode(),
            3 => Message::RetireCarrier(RetireCarrier {
                carrier_generation: x,
            })
            .encode(),
            4 => Message::Prepare(Prepare {
                op_id: x,
                attempt_id: y,
                idempotency_key: s,
            })
            .encode(),
            5 => Message::Ack(Ack {
                op_id: x,
                attempt_id: y,
                ok,
                detail: s,
            })
            .encode(),
            6 => Message::StatelessCall(StatelessCall {
                correlation: x,
                grant_id: y,
                export_name: s,
                args_bytes: v,
            })
            .encode(),
            _ => Message::StatelessReply(StatelessReply {
                correlation: x,
                ok,
                value_bytes: v,
                error_text: s,
            })
            .encode(),
        }
        .unwrap();
        let mut flip = bytes.clone();
        flip[y as usize % bytes.len()] ^= 255;
        let mut trail = bytes.clone();
        trail.push(1);
        for frame in [
            &bytes[..],
            &bytes[..x as usize % bytes.len()],
            &flip,
            &trail,
        ] {
            let exp = if id == 0 {
                Envelope::decode(frame, &b).map(|e| e.encode().unwrap())
            } else {
                Message::decode(frame, &b).map(|m| m.encode().unwrap())
            };
            let mut f = [77; 9];
            let mut data = [88; 128];
            let r = ffi::wire_decode(id != 0, frame, &limits, &mut f, &mut data).unwrap();
            cases += 1;
            match exp {
                Err(e) => {
                    assert_eq!((r.code, r.value, r.limit), error(e));
                    assert_eq!(f, [77; 9]);
                    assert_eq!(data, [88; 128])
                }
                Ok(v) => {
                    assert_eq!(r.code, 0);
                    let mut dst = [0; 256];
                    let a = ffi::wire_encode(r.value as _, &f, &data, &mut dst).unwrap();
                    assert_eq!(a.code, 0);
                    assert_eq!(&dst[..a.value as usize], v);
                }
            }
        }
    }
    println!("{cases} frame results and {variants} enum results matched")
}
