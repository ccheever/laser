use exact_auth_door::{Committed, Fence, Unheld};
use std::sync::{
    atomic::{AtomicU64, Ordering::SeqCst},
    Arc,
};

struct Completion(u32);
impl Committed for Completion {
    fn holding(&self, revision: u64, wait: bool, callback: &mut dyn FnMut()) -> Result<(), Unheld> {
        assert!(wait);
        assert_eq!(revision, 17);
        if self.0 != 1 {
            callback();
        }
        if self.0 == 2 {
            callback();
        }
        if self.0 == 3 {
            Err(Unheld::Unreadable)
        } else {
            Ok(())
        }
    }
}

pub fn cases() {
    let logins = crate::original_store::Logins::default();
    for (op, hi, lo, attempt, rev) in [
        (2, 0, 0, 0, 0),
        (0, 1, 2, 3, 4),
        (2, 1, 2, 3, 0),
        (2, 1, 2, 4, 0),
        (2, 0, 2, 3, 0),
        (0, 0, 2, 4, 4),
        (0, 1, 3, 4, 3),
        (0, 1, 2, 1, 2),
        (0, 2, 2, 4, 3),
        (1, 1, 2, 0, 0),
        (2, 2, 2, 4, 0),
        (1, 2, 2, 0, 0),
        (2, 2, 2, 4, 0),
        (0, 0, 0, 0, 0),
        (2, 0, 0, 0, 0),
        (1, 0, 0, 0, 0),
    ] {
        let door = ((hi as u128) << 64) | lo as u128;
        let result = match op {
            0 => Some(logins.reserve(door, attempt, rev) as u64),
            1 => {
                logins.release(door);
                logins.admits(door, attempt)
            }
            _ => logins.admits(door, attempt),
        };
        println!(
            "slot\t{op}\t{hi}\t{lo}\t{attempt}\t{rev}\t{}\t{}",
            result.is_some(),
            result.unwrap_or_default()
        );
    }
    for mode in 0..4 {
        for now in [0, 1, 2, u64::MAX] {
            let live = Arc::new(AtomicU64::new(1));
            let fence = Fence::new(live.clone(), Arc::new(Completion(mode)), 17);
            live.store(now, SeqCst);
            let mut calls = 0;
            let published = fence
                .holding(|| {
                    calls += 1;
                })
                .is_some();
            println!(
                "fence\t{mode}\t{now}\t{}\t{calls}\t{published}",
                fence.passed()
            );
        }
    }
}
