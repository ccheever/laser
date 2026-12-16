// Only wall time, arm construction and the engine read are fixtures.
// The reference expressions below come directly from the pinned Session.
#[path = "abi/hybrid.rs"]
mod k;
mod exact_core_plan {
    // MAX_CLOCK
}
struct Clock(f64);
impl Clock {
    fn now_ms(&self) -> f64 {
        self.0
    }
}
struct Deadline {
    clock: Clock,
    live_installed: bool,
}
struct Owner {
    deadline: Deadline,
}
struct Time {
    at_ms: f64,
    now_ms: f64,
}
struct Arm {
    time: Time,
}
impl Owner {
    #[inline(never)]
    fn expected(&self, arm: Arm, current_now: f64) -> [u64; 3] {
        // SCHEDULE
        // WAKE
        [
            delay_ms.to_bits(),
            target_ms.to_bits(),
            if target_ms < arm.time.at_ms { 0 } else { 4 },
        ]
    }
}

fn main() {
    let count: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let edges: [u64; 10] = [
        0,
        1 << 63,
        1,
        (1 << 63) | 1,
        f64::INFINITY.to_bits(),
        f64::NEG_INFINITY.to_bits(),
        0x7ff8_0000_0000_1234,
        0x7ff0_0000_0000_0021,
        1f64.to_bits(),
        (-1f64).to_bits(),
    ];
    let mut seed = 0xffe7a12d_u64;
    let mut vectors = Vec::new();
    for i in 0..count {
        let mut next = |step: usize| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            if i < 2000 {
                edges[(i / step) % 10]
            } else {
                seed
            }
        };
        let (live, now, due, reading, tolerance) =
            (next(1), next(10), next(100), next(1), next(10));
        let current = if i < 2000 { now } else { next(1) };
        let installed = i < 1000 || i >= 2000 && i % 2 == 0;
        let reference = Owner {
            deadline: Deadline {
                clock: Clock(f64::from_bits(live)),
                live_installed: installed,
            },
        };
        let arm = Arm {
            time: Time {
                at_ms: f64::from_bits(due),
                now_ms: f64::from_bits(now),
            },
        };
        let want = reference.expected(arm, f64::from_bits(current));
        let mut st = [0; 21];
        st[20] = cfg!(target_arch = "aarch64") as u64;
        let mut out = [0; 3];
        assert!(k::ah_deadlines_install_live_clock(&mut st, installed).unwrap());
        assert!(k::ah_deadlines_set_test_clock_ms(&mut st, live).unwrap());
        assert_eq!(k::ah_deadlines_now(&st, reading).unwrap(), live);
        assert_eq!(
            k::ah_deadlines_next_deadline(
                &mut st, true, 9, now, due, reading, 22, 33, tolerance, &mut out
            )
            .unwrap(),
            1
        );
        assert_eq!(
            [out[0], out[2], st[8], st[9], st[10]],
            [due, 9, now, due, tolerance]
        );
        assert_eq!(k::ah_deadlines_wake_deadline(&mut st, 9, 0).unwrap(), 1);
        for op in [1, 2] {
            assert_eq!(
                k::ah_deadline_step(&mut st, op, 0, reading).unwrap(),
                op as i32 + 1
            );
        }
        let action = k::ah_deadline_step(&mut st, 3, current, reading).unwrap();
        assert_eq!(
            [out[1], st[14], action as u64],
            want,
            "case {i} live={live:x} now={now:x} due={due:x} current={current:x}"
        );
        if i < 2000 {
            for word in [
                installed as u64 | (st[20] << 8),
                live,
                now,
                due,
                reading,
                tolerance,
                current,
                want[0],
                want[1],
                want[2],
            ] {
                vectors.extend_from_slice(&word.to_le_bytes());
            }
        }
    }
    std::fs::write("clock.bin", vectors).unwrap();
    println!("{count}");
}
