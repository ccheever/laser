#![allow(dead_code, unused_imports)]
mod ash {
    include!(concat!(env!("ASH_ABI"), "/shell.rs"));
}
include!(concat!(env!("ASH_ABI"), "/stock-post.rs"));
mod candidate {
    use super::{
        ash,
        stock::{HapticCue, PostStatus, MAX_PENDING_HAPTICS, MAX_POSTS},
    };
    use std::sync::{Arc, Mutex};
    include!("adapter/post.rs");
}
use std::panic::{catch_unwind, AssertUnwindSafe};
fn main() {
    let prior = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    macro_rules! run {
        ($m:ident) => {{
            let q = $m::PostInbox::new();
            let mut first = Vec::new();
            q.push(12, "a".into());
            q.take_batch(&mut first);
            q.push(13, "b".into());
            let second = catch_unwind(AssertUnwindSafe(|| q.take_batch(&mut first))).is_err();
            let count = q.occupied();
            let bad = catch_unwind(AssertUnwindSafe(|| {
                q.finish_batch(
                    (0..129).map(|i| (i, format!("item {i}").into())).collect(),
                    true,
                )
            }))
            .is_err();
            let after = q.occupied();
            let mut tail = Vec::new();
            q.take_batch(&mut tail);
            q.close();
            q.finish_batch(tail.clone(), true);
            (second, count, bad, after, first, tail, q.occupied())
        }};
    }
    let expected = run!(stock);
    let actual = run!(candidate);
    std::panic::set_hook(prior);
    assert_eq!(expected, actual);
    assert_eq!(
        (actual.0, actual.2),
        (cfg!(debug_assertions), cfg!(debug_assertions))
    );
}
