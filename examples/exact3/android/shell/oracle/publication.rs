// Exercise the pinned publication implementation with real ArcSwap slots.
// Force exactly one intervening exchange on every optimistic attempt.
#![allow(dead_code)]
use arc_swap::{ArcSwap, ArcSwapOption};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};
const ACTIVITY_OPTIMISTIC_ATTEMPTS: usize = 3;
mod publication {
    include!(concat!(
        env!("RUST_TREE"),
        "/android/shell/src/crossing/publication.rs"
    ));
}
use publication::*;
struct State<W> {
    activity_receipt: Option<Arc<ActivityReceipt>>,
    value: usize,
    _marker: std::marker::PhantomData<fn() -> W>,
}
impl<W> Clone for State<W> {
    fn clone(&self) -> Self {
        Self {
            activity_receipt: self.activity_receipt.clone(),
            value: self.value,
            _marker: std::marker::PhantomData,
        }
    }
}
struct Shared<W: Send + 'static> {
    state: ArcSwap<State<W>>,
    activity_waking: ArcSwapOption<PendingActivity<W>>,
    activity_offer: ArcSwapOption<PendingActivity<W>>,
    signals: AtomicUsize,
}
impl<W: Send + 'static> Shared<W> {
    fn signal(&self) {
        self.signals.fetch_add(1, Ordering::Relaxed);
    }
}
fn main() {
    println!("pub fn test_ash_writer() -> bool:");
    for budget in [0, 1, 3, 4] {
        let shared: Shared<()> = Shared {
            state: ArcSwap::from_pointee(State {
                activity_receipt: None,
                value: 0,
                _marker: std::marker::PhantomData,
            }),
            activity_waking: ArcSwapOption::empty(),
            activity_offer: ArcSwapOption::empty(),
            signals: AtomicUsize::new(0),
        };
        let attempts = AtomicUsize::new(0);
        let result = shared.activity_update_with(
            budget,
            || {
                shared
                    .state
                    .store(shared.state.load_full().as_ref().clone().into());
                attempts.fetch_add(1, Ordering::Relaxed);
            },
            || {
                assert!(shared.activity_waking.load().is_some());
                assert!(shared.activity_offer.load().is_some());
                assert_eq!(shared.signals.load(Ordering::Relaxed), 1);
            },
            |_, next| {
                next.value += 1;
                std::ops::ControlFlow::Continue((next.value, true))
            },
        );
        assert_eq!(result, 1);
        assert_eq!(shared.signals.load(Ordering::Relaxed), 2);
        assert!(shared.pending_activity().is_none());
        let n = attempts.load(Ordering::Relaxed);
        for i in 0..=n {
            println!(
                "\tif ash_attempt(tried: {i}, budget: {budget})!={}: return false",
                i < n
            );
        }
    }
    println!("\treturn true");
}
