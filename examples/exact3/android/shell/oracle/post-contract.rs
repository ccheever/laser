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
    macro_rules! observe {
        ($m:ident, $n:expr, $rearm:expr) => {{
            use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};
            let q = $m::PostInbox::new();
            let wakes = Arc::new(AtomicUsize::new(0));
            let counter = wakes.clone();
            q.set_wake(Arc::new(move || { counter.fetch_add(1, Ordering::SeqCst); }));
            let panicked = catch_unwind(AssertUnwindSafe(|| {
                q.finish_batch((0..$n).map(|i| (i, "item".into())).collect(), $rearm);
            })).is_err();
            (panicked, wakes.load(Ordering::SeqCst), q.occupied(),
             q.try_push(1, "next".into()), wakes.load(Ordering::SeqCst))
        }};
    }
    for n in [0, 1, 127, 128, 129, 186] {
        for rearm in [false, true] {
            let stock = observe!(stock, n, rearm);
            let candidate = observe!(candidate, n, rearm);
            if stock != candidate {
                eprintln!("tail={n} rearm={rearm} stock={stock:?} K={candidate:?}");
            }
            assert_eq!(stock, candidate);
        }
    }
    // finish_batch accepts text that a fresh push would refuse. A UTF-8
    // scalar can straddle two K page loans in the same returned command.
    macro_rules! text_roundtrip {
        ($m:ident) => {{
            let q = $m::PostInbox::new();
            let mut out = Vec::new();
            let mut statuses = Vec::new();
            for (i, length) in [0, 1, 65535, 65536, 65537].into_iter().enumerate() {
                statuses.push(q.try_push(i as u64, "x".repeat(length).into_boxed_str()));
            }
            q.take_batch(&mut out);
            let first = std::mem::take(&mut out);
            let text = format!("{}🦀{}é", "a".repeat(65535), "b".repeat(65532));
            q.finish_batch(vec![(u64::MAX, text.into_boxed_str())], false);
            q.take_batch(&mut out);
            (statuses, first, out)
        }};
    }
    assert_eq!(text_roundtrip!(stock), text_roundtrip!(candidate));
    macro_rules! wrap_growth {
        ($m:ident) => {{
            let q=$m::PostInbox::new();
            for i in 0..126 { assert!(q.push(i,"x".into())); }
            q.take_batch(&mut Vec::new());
            q.finish_batch(Vec::new(),false);
            for i in 0..6 { assert!(q.push(i+800,format!("new {i}").into())); }
            let failed=catch_unwind(AssertUnwindSafe(||q.finish_batch(
                (0..128).map(|i|(i,format!("tail {i}").into())).collect(),false))).is_err();
            let mut out=Vec::new();
            q.take_batch(&mut out);
            (failed,out)
        }};
    }
    assert_eq!(wrap_growth!(stock),wrap_growth!(candidate));
    let expected = run!(stock);
    let actual = run!(candidate);
    std::panic::set_hook(prior);
    assert_eq!(expected, actual);
    assert_eq!(
        (actual.0, actual.2),
        (cfg!(debug_assertions), cfg!(debug_assertions))
    );
}
