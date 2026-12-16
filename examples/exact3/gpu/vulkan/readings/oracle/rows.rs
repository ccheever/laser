use std::sync::atomic::{AtomicBool, Ordering};

mod k {
    include!("joined/abi/traced.rs");
}
include!("rows.in");

#[test]
fn compile_order() {
    // Only the test compiler has dealt returns. Compare after each guard
    // drops. A waiting second is retried after the release, never spun here.
    for free in 0..8 {
        let compiler = Compiler {
            first: AtomicBool::new(false),
        };
        let mut rows = Vec::new();
        let mut expected = Vec::new();
        for (i, turn) in std::iter::repeat_n(Turn::Free, free)
            .chain([Turn::First, Turn::Second])
            .enumerate()
        {
            let before = compiler.first.load(Ordering::Acquire);
            drop(compiler.turn(turn));
            let released = compiler.first.load(Ordering::Acquire) && !before;
            rows.extend([u64::MAX, i as u64, turn as u64, 0, 99]);
            expected.push(1 + u64::from(released));
        }
        assert_eq!(k::gv_readings_turns(&mut rows), Ok(0));
        assert_eq!(
            rows.chunks_exact(5).map(|r| r[4]).collect::<Vec<_>>(),
            expected
        );
    }
}

#[test]
fn launch_requests() {
    for &(mode, process, code, events) in LAUNCHES {
        let mut q = [0; 20];
        q[3] = mode;
        q[4] = process;
        let mut name = [0; 11];
        assert_eq!(k::gv_readings_cache_name(process, &mut name), Ok(0));
        assert_eq!(name.as_slice(), cache_name(process as usize).as_bytes());
        for &[op, value] in events {
            assert_eq!(k::gv_reading_step(&mut q), Ok(1));
            assert_eq!(q[2], 3616 + op);
            q[8] = q[1];
            q[10] = value;
            match op {
                4 => {
                    assert_eq!(&q[16..19], &OPEN[mode as usize]);
                    q[10] = 0x123456789;
                }
                5 | 20 => {
                    assert_eq!(&q[16..19], &OPEN[if op == 5 { 2 } else { 3 }]);
                    assert_eq!(q[19], 0x123456789);
                    q[10] = u64::MAX;
                }
                6 | 7 | 21 => assert_eq!(q[19], u64::MAX),
                24 => assert_eq!(q[19], 0x123456789),
                _ => (),
            }
        }
        assert_eq!(
            k::gv_reading_step(&mut q),
            Ok(if code == 0 { 0 } else { 2 })
        );
        assert_eq!((q[5], q[14], q[15]), (code, 0, 0));
    }
}

#[test]
fn timed_samples() {
    for &(process, kind, code, events) in SETS {
        let mut q = [0; 183];
        q[6] = process;
        q[7] = kind;
        let mut blocks = Vec::new();
        for &[op, device, frames, again, cpu, wall, off] in events {
            assert_eq!(k::gv_readings_frames(&mut q), Ok(1));
            assert_eq!(&q[2..6], &[3648 + op, device, frames, again]);
            q[11] = q[1];
            q[13..16].copy_from_slice(&[cpu, wall, off]);
            if op == 5 && kind != 2 {
                let index = blocks.len() as u64;
                let mhz = (index % 2 == 0).then_some(2500.0);
                blocks.push(Block {
                    frames,
                    times: [cpu, wall, off].map(f64::from_bits),
                    drained: f64::from_bits(wall) + 1.,
                    mhz,
                    counted: [Some([index, 3, 4]), None],
                    ..Default::default()
                });
            }
        }
        assert_eq!(
            k::gv_readings_frames(&mut q),
            Ok(if code == 0 { 0 } else { 2 })
        );
        if code != 0 || kind == 2 {
            continue;
        }
        assert_eq!(q[17], blocks.len() as u64);
        let mut table = Vec::new();
        let owner = said(&mut table, "frame");
        owner.capacities = vec![Some(300), Some(850), None];
        owner.most = Some(1);
        owner.counting = Some([true, false]);
        let caps: Vec<u64> = owner
            .capacities
            .iter()
            .map(|c| c.map(u64::from).unwrap_or(1 << 32))
            .collect();
        let headers = [
            process,
            0,
            caps.len() as u64,
            owner.most.unwrap() as u64,
            1,
            0,
            1,
        ];
        let mut input = Vec::new();
        for (i, b) in blocks.iter().enumerate() {
            let [cpu, wall, off] = b.times.map(f64::to_bits);
            input.extend([
                process,
                kind,
                i as u64,
                b.frames,
                cpu,
                wall,
                off,
                b.drained.to_bits(),
                b.mhz.unwrap_or_default().to_bits(),
                u64::from(b.mhz.is_some()),
                1,
                0,
                (i % 3) as u64,
            ]);
            assert!(check_counters(b, owner).is_ok());
        }
        let mut result = vec![99; blocks.len() * 6];
        assert_eq!(
            k::gv_readings_samples(&headers, &caps, &input, &mut result),
            Ok(0)
        );
        for (i, (r, b)) in result.chunks_exact(6).zip(&blocks).enumerate() {
            assert_eq!((r[0], r[1]), (owner.most.unwrap() as u64, caps[i % 3]));
            if b.busy().is_nan() {
                assert!(f64::from_bits(r[2]).is_nan())
            } else {
                assert_eq!(r[2], b.busy().to_bits())
            }
            assert_eq!(r[3], u64::from(b.estimate().is_some()));
            assert_eq!(r[4], b.estimate().unwrap_or_default().to_bits());
            assert_eq!(r[5], b.drained.to_bits());
        }
        let before = result.clone();
        owner.counting = None;
        assert!(check_counters(&blocks[0], owner).is_err());
        assert_eq!(
            k::gv_readings_samples(&[process, 0, 3, 1, 0, 0, 0], &caps, &input, &mut result),
            Ok(2)
        );
        assert_eq!(result, before);
    }
}
