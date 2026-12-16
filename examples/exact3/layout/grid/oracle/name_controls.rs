// Exercise each public method with an observable result. The two owners
// have different types. Compare their published state through Debug.
extern crate alloc;
extern crate self as gd_native;
include!("names.rs");
mod adapter {
    include!("adapter.rs");
}
use adapter::GridLineNames as K;
use exact_layout_grid::GridLineNames as Rust;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

thread_local! {
    static ENTRY: std::cell::Cell<&'static str> = const { std::cell::Cell::new("") };
}
static CHANGE: AtomicBool = AtomicBool::new(false);
static SEEN: AtomicBool = AtomicBool::new(false);

fn change() -> bool {
    SEEN.store(true, Relaxed);
    CHANGE.load(Relaxed)
}

const TEMPLATE: &str = "[x] 1fr [y]";
const EXTRA: &str = "[z] 1px";
fn fixture() -> Rust {
    Rust::split_template(TEMPLATE).unwrap().1
}
fn other() -> Rust {
    Rust::split_template(EXTRA).unwrap().1
}

fn main() {
    macro_rules! compare {
        ($entry:ident, $reference:expr, $candidate:expr) => {{
            let expected = format!("{:?}", $reference);
            for change in [false, true] {
                SEEN.store(false, Relaxed);
                CHANGE.store(change, Relaxed);
                ENTRY.set(stringify!($entry));
                let reply = $candidate;
                ENTRY.set("");
                CHANGE.store(false, Relaxed);
                assert!(SEEN.load(Relaxed), "no binding call {}", stringify!($entry));
                let actual = format!("{reply:?}");
                if change {
                    assert_ne!(actual, expected, "ignored K reply {}", stringify!($entry));
                } else {
                    assert_eq!(actual, expected, "stock mismatch {}", stringify!($entry));
                }
            }
            println!("checked {}", stringify!($entry));
        }};
    }
    compare!(
        valid_name,
        exact_layout_grid::is_grid_line_name("x"),
        adapter::valid_name("x")
    );
    compare!(
        split_template,
        Rust::split_template(TEMPLATE),
        K::split_template(TEMPLATE)
    );
    let repeated = "repeat(auto-fit, [x] 1fr)";
    compare!(
        split_repeated_template,
        Rust::split_repeated_template(repeated, 2),
        K::split_repeated_template(repeated, 2)
    );
    let rows = &["a b", "a c"];
    compare!(from_areas, Rust::from_areas(rows), K::from_areas(rows));
    compare!(area_tracks, Rust::area_tracks(rows), K::area_tracks(rows));
    let names = || K::split_template(TEMPLATE).unwrap().1;
    // Prepare the receivers before selecting a fault in the next operation.
    let mut receivers = (0..6).map(|_| names()).collect::<Vec<_>>().into_iter();
    compare!(
        with_explicit_tracks,
        fixture().with_explicit_tracks(8),
        receivers.next().unwrap().with_explicit_tracks(8)
    );
    compare!(
        set_explicit_tracks,
        {
            let mut r = fixture();
            r.set_explicit_tracks(9);
            r
        },
        {
            let mut k = receivers.next().unwrap();
            k.set_explicit_tracks(9);
            k
        }
    );
    let rhs = K::split_template(EXTRA).unwrap().1;
    compare!(
        merge,
        {
            let mut r = fixture();
            r.merge(&other());
            r
        },
        {
            let mut k = receivers.next().unwrap();
            k.merge(&rhs);
            k
        }
    );
    let k = names();
    let r = fixture();
    compare!(resolve, r.resolve("x"), k.resolve("x"));
    compare!(
        resolve_edge,
        r.resolve_edge("y", true),
        k.resolve_edge("y", true)
    );
    compare!(
        resolve_nth,
        r.resolve_nth("x", 1, 1, false),
        k.resolve_nth("x", 1, 1, false)
    );
    compare!(
        resolve_span_from,
        r.resolve_span_from(1, 1, "y", true, 1),
        k.resolve_span_from(1, 1, "y", true, 1)
    );
    compare!(
        resolve_pair,
        r.resolve_pair(["x", "y"], 1, false),
        k.resolve_pair(["x", "y"], 1, false)
    );
}
