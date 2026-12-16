// Compile both implementations in this target with exactly the same flags.
#![allow(dead_code)]
use exact_js_test262::run;
use run::State;
use std::panic::{catch_unwind, AssertUnwindSafe};
include!(env!("T262_BINDINGS"));
#[path = "aux/installed.rs"]
mod mixed;
#[path = "../src/totals.rs"]
mod stock;

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let checked = env!("T262_CHECKED") == "yes";
    assert_ne!(cfg!(debug_assertions), checked);
    for i in 0..5 {
        let mut a = stock::Totals::default();
        let mut b = mixed::Totals::default();
        let state = if i == 2 {
            State::TimedOut
        } else {
            State::Passed
        };
        macro_rules! prepare {
            ($x:ident) => {
                match i {
                    0 => $x.selected = usize::MAX,
                    1 => $x.dirs.entry("a".into()).or_default()[0] = usize::MAX,
                    2 => *$x.reasons.entry("timed out".into()).or_default() = usize::MAX,
                    3 => {
                        $x.dirs.insert("a/x".into(), [usize::MAX; 7]);
                        $x.dirs.insert("a/y".into(), [1; 7]);
                    }
                    _ => {}
                }
            };
        }
        prepare!(a);
        prepare!(b);
        let x = catch_unwind(AssertUnwindSafe(|| a.add("test/a/f.js", &state))).is_err();
        let y = catch_unwind(AssertUnwindSafe(|| b.add("test/a/f.js", &state))).is_err();
        assert_eq!(x, checked && i < 3);
        assert_eq!(x, y);
        assert_eq!(a.selected, b.selected);
        assert_eq!(a.dirs, b.dirs);
        assert_eq!(a.passing, b.passing);
        assert_eq!(a.reasons, b.reasons);
        assert_eq!(
            catch_unwind(|| a.counted()).ok(),
            catch_unwind(|| b.counted()).ok()
        );
        assert_eq!(
            catch_unwind(|| a.areas()).ok(),
            catch_unwind(|| b.areas()).ok()
        );
        assert_eq!(
            catch_unwind(|| stock::Totals::table(&a.dirs)).ok(),
            catch_unwind(|| mixed::Totals::table(&b.dirs)).ok()
        );
    }
    println!("5");
}
