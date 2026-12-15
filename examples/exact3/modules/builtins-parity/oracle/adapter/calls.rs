// These tests also run on the original Rust crate, where every one must fail.
use super::*;
std::thread_local! {
    static WATCH: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
}
pub fn hit(name: &'static str) {
    WATCH.with(|w| {
        if w.get() == Some(name) {
            w.set(None);
        }
    });
}
macro_rules! check {
    ($test:ident,$name:literal,$expr:expr) => {
        #[test]
        fn $test() {
            WATCH.with(|w| w.set(Some($name)));
            let _ = $expr;
            assert!(
                WATCH.with(|w| w.get().is_none()),
                "missing K call {}",
                $name
            );
        }
    };
}
fn session() -> WakeLockSession {
    WakeLockSession::new(WakeLockBackend::AppleIdleTimer)
}
check!(
    open,
    "bi_open",
    dispatch_open_url("a:b", &["a".into()].into(), |_| Ok(()))
);
check!(
    share,
    "bi_share",
    validate_share_payload(&SharePayload {
        title: None,
        text: Some("x".into()),
        url: None,
        png_bytes: None
    })
);
check!(new, "bi_wake", session());
macro_rules! op {
    ($name:ident $(,$arg:expr)?) => {
        #[test] fn $name(){
            #[allow(unused_mut)]
            let mut s=session();
            WATCH.with(|w|w.set(Some("bi_wake")));
            let _=s.$name($($arg)?);
            assert!(WATCH.with(|w|w.get().is_none()),"missing K call bi_wake");
        }
    }
}
op!(backend);
op!(is_os_lock_active);
op!(acquire);
op!(release, 1);
op!(destroy);
