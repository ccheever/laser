// Feed the generated owner ABI the same rows as the K arena replay.
include!(env!("GD_SESSION"));
use host::Session;

fn fresh() -> Session {
    let mut s = Session::new(1).unwrap();
    s.create(0).unwrap();
    s
}
fn replay(row: &[u32]) {
    let [first, end, stage, target, gap, flexible, group] = row[..7] else {
        unreachable!()
    };
    let mut s = fresh();
    assert!(s
        .begin(
            0,
            first,
            end,
            stage,
            target as i32,
            gap as i32,
            flexible != 0,
            group
        )
        .unwrap());
    assert!(!s
        .begin(
            0,
            first,
            end,
            stage,
            target as i32,
            gap as i32,
            flexible != 0,
            group
        )
        .unwrap());
    let mut plan = fresh();
    assert!(plan.init_plan(0).unwrap());
    let mut i = 7 + (end - first) as usize * 12;
    assert!(plan.ensure(0, row[i]).unwrap());
    let initial = row[i + 1];
    i += 2;
    for _ in 0..initial {
        let v = [1, 0, 1, u64::from(row[i]), row[i + 1] as i32 as u64];
        assert!(plan.publish(0, &v).unwrap());
        i += 2;
    }
    loop {
        let at = s.requested_in(0, end).unwrap();
        assert_eq!(s.requested(0).unwrap(), at);
        let mut t = [0; 9];
        if at != u32::MAX {
            assert!((first..end).contains(&at));
            assert_eq!(s.requested_in(0, at).unwrap(), u32::MAX - 1);
            let j = 7 + (at - first) as usize * 12;
            let v = &row[j..j + 12];
            t = [
                v[0].into(),
                v[4].into(),
                v[5] as i32 as u64,
                u64::from(v[6]) | (u64::from(v[7]) << 32),
                0,
                v[8] as i32 as u64,
                v[9].into(),
                v[10] as i32 as u64,
                v[11].into(),
            ];
        }
        let mut a = [u64::MAX; 5];
        let done = s.advance(0, &t, &mut a).unwrap();
        assert_eq!(done, row[i] != 0);
        assert_eq!(a[0], u64::from(row[i]) + 1);
        assert_eq!(a[1], u64::from(row[i + 1]));
        assert!(plan.publish(0, &a).unwrap());
        assert_eq!(plan.empty(0).unwrap(), row[i + 7] == 0);
        i += 8;
        if done {
            break;
        }
    }
    let mut dst = [u64::MAX; 2];
    while plan.pop(0, &mut dst).unwrap() {
        assert_eq!(dst, [row[i] as u64, row[i + 1] as i32 as u64]);
        i += 2;
    }
    assert!(plan.empty(0).unwrap());
    assert_eq!(i, row.len());
}
// The scan beyond the default grid limit must publish its visit before the round can finish.
// Dropping the in-progress span must also permit reuse of its owner slot.
fn scan_capacity() {
    let mut s = fresh();
    assert!(s.empty(0).unwrap());
    assert!(s.begin(0, 0, 4097, 4, 0, 0, false, 1).unwrap());
    let mut action = [0; 5];
    for index in 0..4097 {
        assert_eq!(s.requested_in(0, 4097).unwrap(), index);
        assert!(!s.advance(0, &[0; 9], &mut action).unwrap());
        assert_eq!(action, [1, 1, 0, u64::from(index), 0]);
    }
    assert_eq!(s.requested(0).unwrap(), u32::MAX);
    s.destroy(0).unwrap();
    assert!(s.empty(0).is_err());
    s.create(0).unwrap();
    assert!(s.begin(0, 1, 2, 0, 7, 0, false, 1).unwrap());
    assert_eq!(s.requested(0).unwrap(), 1);
}

// Two unequal usize groups can have the same low word. The original
// limit is uncapped only if the complete group matches.
fn group_pair(group: u64, expected: &[(u64, u64)]) {
    let mut s = fresh();
    assert!(s.begin_wide(0, 0, 2, 5, 201, 0, false, group).unwrap());
    let mut plan = fresh();
    assert!(plan.init_plan(0).unwrap());
    assert!(plan.ensure(0, 2).unwrap());
    for _ in 0..9 {
        let at = s.requested_in(0, 2).unwrap();
        let row = match at {
            0 => [1, 1, 0, 0, 0, 0, 1, 101, 1 << 32],
            1 => [1, 1, 0, 0, 0, 0, 0, 0, 0],
            _ => [0; 9],
        };
        let mut a = [0; 5];
        let done = s.advance(0, &row, &mut a).unwrap();
        assert!(plan.publish(0, &a).unwrap());
        if done {
            for &(i, v) in expected {
                let mut dst = [0; 2];
                assert!(plan.pop(0, &mut dst).unwrap());
                assert_eq!(dst, [i, v]);
            }
            assert!(plan.empty(0).unwrap());
            return;
        }
    }
    panic!("group scan did not finish");
}
fn main() {
    group_pair(1 << 32, &[(0, 151), (1, 50)]);
    group_pair(0, &[(1, 100)]);
    // The span width fits in one even near the end of the index space.
    let mut last = fresh();
    assert!(last
        .begin(0, u32::MAX - 2, u32::MAX - 1, 4, 0, 0, false, 1)
        .unwrap());
    let mut action = [0; 5];
    assert!(!last.advance(0, &[0; 9], &mut action).unwrap());
    assert_eq!(action, [1, 1, 0, u64::from(u32::MAX - 2), 0]);
    scan_capacity();
    let mut s = fresh();
    assert!(!s.begin(0, 2, 1, 0, 8, 1, false, 0).unwrap());
    assert!(s.begin(0, 4096, 4096, 0, 8, 1, false, 0).unwrap());
    assert_eq!(s.requested_in(0, 0).unwrap(), u32::MAX);
    assert!(s.advance(0, &[0; 9], &mut [0; 5]).unwrap());
    let mut p = fresh();
    assert!(p.init_plan(0).unwrap());
    assert!(!p.publish(0, &[1, 0, 1, 0, 17]).unwrap());
    assert!(p.ensure(0, 4096).unwrap());
    assert!(!p.publish(0, &[0; 5]).unwrap());
    assert!(!p.publish(0, &[1, 0, 1, 4096, 17]).unwrap());
    assert!(p.publish(0, &[1, 0, 2, 4095, u64::MAX]).unwrap());
    let mut dst = [0; 2];
    assert!(p.pop(0, &mut dst).unwrap());
    assert_eq!(dst, [4095, u64::MAX]);
    assert!(p.ensure(0, 4097).unwrap());
    assert!(p.ensure(0, 32767).unwrap());
    assert!(p.publish(0, &[1, 0, 1, 32766, 17]).unwrap());
    assert!(p.pop(0, &mut dst).unwrap());
    assert_eq!(dst, [32766, 17]);
    let mut count = 0;
    for line in include_str!("vectors.tsv").lines() {
        if let Some(raw) = line.strip_prefix("spread ") {
            let row: Vec<u32> = raw.split_whitespace().map(|n| n.parse().unwrap()).collect();
            replay(&row);
            count += 1;
        }
    }
    assert!(count > 0);
    println!("{count}");
}
