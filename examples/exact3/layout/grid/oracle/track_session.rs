// Replay the recorded spread transaction across separate plan and span handles.
include!("session.rs");

mod arithmetic {
    include!("tracks.rs");
}

fn main() {
    use arithmetic::ffi::{gd_share, GdWide, LaserError};
    let bad = GdWide { lo: 1 << 63, hi: 0 };
    assert_eq!(
        gd_share(1, bad, GdWide::default()),
        Err(LaserError::ContractViolation)
    );
    let mut session = host::Session::new(2).unwrap();
    let mut count = 0;
    for row in include_str!(env!("TRACK_CASES")).lines() {
        let Some(row) = row.strip_prefix("spread ") else {
            continue;
        };
        let v: Vec<_> = row
            .split_whitespace()
            .map(|w| w.parse::<i64>().unwrap() as u32)
            .collect();
        let [first, end, stage, target, gap, flexible, group] = v[..7] else {
            unreachable!()
        };
        session.create(0).unwrap();
        session.create(1).unwrap();
        assert!(session.init_plan(0).unwrap());
        let begin = |s: &mut host::Session| {
            s.begin(
                1,
                first,
                end,
                stage,
                target as i32,
                gap as i32,
                flexible != 0,
                group,
            )
            .unwrap()
        };
        assert!(begin(&mut session));
        assert!(!begin(&mut session));
        let mut i = 7 + (end - first) as usize * 12;
        assert!(session.ensure(0, v[i]).unwrap());
        let initial = v[i + 1];
        i += 2;
        for _ in 0..initial {
            let action = [1, 0, 1, v[i] as u64, v[i + 1] as i32 as u64];
            assert!(session.publish(0, &action).unwrap());
            i += 2;
        }
        loop {
            let at = session.requested_in(1, end).unwrap();
            assert_eq!(session.requested(1).unwrap(), at);
            let mut track = [0; 9];
            if at != u32::MAX {
                assert!((first..end).contains(&at));
                assert_eq!(session.requested_in(1, at).unwrap(), u32::MAX - 1);
                assert_eq!(session.requested_in(1, at + 1).unwrap(), at);
                let t = &v[7 + (at - first) as usize * 12..];
                track = [
                    t[0] as u64,
                    t[4] as u64,
                    t[5] as i32 as u64,
                    t[6] as u64 | (t[7] as u64) << 32,
                    0,
                    t[8] as i32 as u64,
                    t[9] as u64,
                    t[10] as i32 as u64,
                    t[11] as u64,
                ];
            }
            let mut action = [0; 5];
            let done = session.advance(1, &track, &mut action).unwrap();
            assert_eq!(done, v[i] != 0);
            assert_eq!(action[0], v[i] as u64 + 1);
            assert_eq!(action[1], v[i + 1] as u64);
            assert!(session.publish(0, &action).unwrap());
            assert_eq!(session.empty(0).unwrap(), v[i + 7] == 0);
            i += 8;
            if done {
                break;
            }
        }
        let mut dst = [0; 2];
        while session.pop(0, &mut dst).unwrap() {
            assert_eq!(dst, [v[i] as u64, v[i + 1] as i32 as u64]);
            i += 2;
        }
        assert_eq!(i, v.len());
        session.destroy(1).unwrap();
        session.destroy(0).unwrap();
        assert!(session.empty(0).is_err());
        count += 1;
    }
    println!("{count}");
}
