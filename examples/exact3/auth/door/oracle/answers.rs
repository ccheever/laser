// An extra named contract test, compiled against both the untouched
// crate and the linked overlay. It observes the public API only.
fn main() {}

#[cfg(test)]
mod contract {
    use exact_auth_door::{Committed, Fence, Unheld};
    use std::sync::{atomic::AtomicU64, Arc};

    struct Once;
    impl Committed for Once {
        fn holding(&self, revision: u64, wait: bool, run: &mut dyn FnMut()) -> Result<(), Unheld> {
            assert_eq!(revision, 17, "lease revision");
            assert!(wait);
            run();
            Ok(())
        }
    }

    #[test]
    fn eligible_hold_publishes_the_callback_value() {
        let fence = Fence::new(Arc::new(AtomicU64::new(8)), Arc::new(Once), 17);
        assert!(!fence.passed(), "new fence already passed");
        let mut calls = 0;
        let value = fence.holding(|| {
            calls += 1;
            42
        });
        assert_eq!(calls, 1, "callback count");
        assert_eq!(value, Some(42), "published callback value");
    }
}

#[cfg(test)]
#[path = "../tests/support/mod.rs"]
mod support;

#[test]
fn cold_door_has_no_outstanding_work() {
    let world = support::World::new();
    let host = world.launch_with(Vec::new(), std::time::Duration::from_secs(5));
    assert!(host.door.settled(), "cold door readiness");
}

#[test]
fn literal_header_stays_unchanged() {
    let headers = vec![("A".to_owned(), "literal".to_owned())];
    let filled = exact_auth_door::fill(headers.clone(), "S", |_| false, |_| Ok(None));
    assert_eq!(filled.unwrap(), headers);
}
