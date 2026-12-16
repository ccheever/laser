use std::panic::{catch_unwind, AssertUnwindSafe};

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut cases = 0;
    for held in [0, usize::MAX - 2, usize::MAX - 1, usize::MAX] {
        for waiting in 0..=6 {
            let mut queue = [0; 19];
            queue[17] = waiting;
            let expected = catch_unwind(|| held + waiting as usize).ok();
            let actual = catch_unwind(|| discarded(&queue, held)).ok();
            assert_eq!(expected, actual);
            cases += 1;
        }
    }
    for head in [0, u64::MAX - 1, u64::MAX] {
        for grant in [0, u64::MAX - 1, u64::MAX] {
            let mut state = [0; 24];
            ffi::pw_launch(&mut state, 1, true).unwrap();
            state[10] = grant;
            state[18] = 3;
            let mut expected = state;
            let answer = catch_unwind(AssertUnwindSafe(|| {
                let Some(seq) = head.checked_add(1) else { return 24 };
                expected[10] += 1;
                expected[20] = seq;
                18
            })).ok();
            let actual = catch_unwind(AssertUnwindSafe(|| dispatch(&mut state, 17, 0, head))).ok();
            assert_eq!(actual, answer);
            assert_eq!(state, expected);
            if actual == Some(18) {
                assert_eq!(ffi::pw_grant_number(&state).unwrap(), grant);
            }
            cases += 1;
        }
    }
    println!("{cases}");
}
