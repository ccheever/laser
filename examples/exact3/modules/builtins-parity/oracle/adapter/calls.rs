// Scratch integration tests only. Arm after setup and consume exactly one
// successful ABI return on the current test thread.
use super::*;
std::thread_local! {
    static WATCH: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
}
pub fn hit(name: &'static str) -> bool {
    WATCH.with(|w| {
        if w.get() != Some(name) {
            return false;
        }
        w.set(None);
        true
    })
}
fn probe<T: std::fmt::Debug + PartialEq>(name: &'static str, run: impl Fn(&dyn Fn()) -> T) {
    let ordinary = run(&|| {});
    let changed = run(&|| WATCH.with(|w| w.set(Some(name))));
    assert!(WATCH.with(|w| w.get().is_none()), "missing K call {}", name);
    assert_ne!(ordinary, changed, "ignored K result {}", name);
}
macro_rules! check {
    ($test:ident,$name:literal,$expr:expr) => {
        #[test]
        fn $test() {
            probe($name, |arm| {
                arm();
                $expr
            })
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
check!(new, "bi_wake", session().backend());
macro_rules! op {
    ($name:ident $(,$arg:expr)?) => {
        #[test] fn $name(){
            probe("bi_wake",|arm|{
                #[allow(unused_mut)]
                let mut s=session();
                arm();
                s.$name($($arg)?)
            })
        }
    }
}
op!(backend);
op!(is_os_lock_active);
op!(acquire);
op!(release, 1);
#[test]
fn destroy() {
    probe("bi_wake", |arm| {
        let mut s = session();
        arm();
        s.destroy();
        s.acquire()
    })
}

fn duplicate_payload() -> bool {
    let pairs = [("title", ()), ("title", ())];
    let map =
        serde::de::value::MapDeserializer::<_, serde::de::value::Error>::new(pairs.into_iter());
    <SharePayload as serde::Deserialize>::deserialize(map).is_ok()
}
check!(field_name, "bi_field_index", duplicate_payload());
check!(duplicate_field, "bi_field_step", duplicate_payload());
check!(
    wake_label,
    "bi_parse_backend",
    <WakeLockBackend as serde::Deserialize>::deserialize(serde::de::value::StrDeserializer::<
        serde::de::value::Error,
    >::new("apple-idle-timer"))
    .unwrap()
);
