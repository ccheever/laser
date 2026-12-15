//! Compare the generated native paged owner with the private Rust recordings.
#[allow(dead_code, unused_imports)]
mod binding {
    include!(concat!(env!("TMPDIR"), "/parts/parts.rs"));
}
use binding::host::Session;

fn session() -> Session {
    let mut s = Session::new(1).unwrap();
    s.create(0).unwrap();
    s
}

fn main() {
    let data = std::fs::read("parts.bin").unwrap();
    let mut words = data
        .chunks_exact(4)
        .map(|b| u32::from_le_bytes(b.try_into().unwrap()));
    let mut cases = 0;
    while let Some(n) = words.next() {
        let mut input = || words.next().unwrap();
        let pops = input();
        let steps = input();
        let discard = input() != 0;
        let width = input();
        let polls = input();
        let credit = input();
        let count = input();
        let last = (u64::from(input()) | (u64::from(input()) << 32)) as i64;
        let mut s = session();
        assert!(s.schedule(0, steps as u8).unwrap());
        let items: Vec<_> = (0..n).collect();
        if n > 0 {
            assert!(!s.append(0, &items, n - 1).unwrap());
            assert_eq!(s.count(0).unwrap(), 0);
        }
        assert!(s.append(0, &items, n).unwrap());
        assert_eq!(s.page_stats(0, "rows").unwrap().blocks, n.div_ceil(256));
        for _ in 0..pops {
            let v = input();
            let expected = if v == u32::MAX { -1 } else { i64::from(v) };
            assert_eq!(s.pop(0).unwrap(), expected);
        }
        assert_eq!(s.count(0).unwrap(), count);
        if s.last(0).unwrap() != -1 {
            assert_eq!(s.last(0).unwrap(), i64::from(count) - 1);
            assert!(s.replace(0, count - 1, u32::MAX).unwrap());
        }
        if count > 1 {
            assert!(s.replace(0, 1, 0xabcd).unwrap());
        }
        assert_eq!(s.last(0).unwrap(), last);
        let expected: Vec<_> = (0..count).map(|_| input()).collect();
        for (i, &v) in expected.iter().enumerate() {
            assert_eq!(s.get(0, i as u32).unwrap(), i64::from(v));
        }
        assert_eq!(s.get(0, count).unwrap(), -1);
        assert!(!s.replace(0, count, 7).unwrap());
        let mut dst = vec![0; count as usize];
        if !discard && count != 0 {
            assert_eq!(s.step(0, false, width, &mut []).unwrap(), -2);
            assert_eq!(s.steps(0).unwrap(), steps as u8);
        }
        for i in 1..=polls {
            let status = s.step(0, discard, width, &mut dst).unwrap();
            assert!(!s.push(0, 9).unwrap());
            assert!(!s.append(0, &[], u32::MAX).unwrap());
            assert!(!s.replace(0, 0, 9).unwrap());
            assert_eq!(s.last(0).unwrap(), -1);
            if i < polls {
                assert_eq!(status, -1);
                assert_eq!(s.step(0, !discard, width, &mut dst).unwrap(), -3);
            } else {
                assert_eq!(status, if discard { 0 } else { i64::from(count) });
            }
        }
        if !discard {
            assert_eq!(expected, dst);
        }
        assert_eq!(s.count(0).unwrap(), 0);
        assert_eq!(s.steps(0).unwrap(), credit as u8);
        assert_eq!(s.step(0, discard, width, &mut dst).unwrap(), -3);
        let blocks = s.page_stats(0, "rows").unwrap().blocks;
        assert_eq!(s.retire().count(), blocks as usize);
        cases += 1;
    }
    // Drop during suspension and before the first poll. Include both page
    // counts from preparation_cancelled_before_poll_retires_item_chunks_in_steps.
    let mut cancellations = 0;
    for len in [1, 256, 257, 8192, 65536] {
        for suspend in [false, true] {
            let mut s = session();
            assert!(s.schedule(0, 255).unwrap());
            assert!(s.append(0, &vec![3; len], len as u32).unwrap());
            if suspend {
                assert_eq!(s.step(0, false, 4, &mut vec![0; len]).unwrap(), -1);
            }
            let mut retirement = s.retire();
            let mut left = len.div_ceil(256);
            while left > 0 {
                assert_eq!(retirement.size_hint(), (left, Some(left)));
                assert_eq!(retirement.next(), Some(()));
                left -= 1;
            }
            assert_eq!(retirement.next(), None);
            cancellations += 1;
        }
    }
    println!("{cases} {cancellations}");
}
