// Compiled only in a disposable copy of the adapter. Each entry into an
// adapter method opens a frame; a completed FFI call marks every open frame
// whose policy names that K function. A frame that closes without such a
// return is reported, so one input answered without K is seen even when other
// inputs of the same method do reach K.
use std::cell::RefCell;
struct Frame {
    method: &'static str,
    targets: &'static [&'static str],
    label: String,
    hit: bool,
}
thread_local! {
    static STACK: RefCell<Vec<Frame>> = RefCell::new(Vec::new());
    static SEEN: RefCell<std::collections::BTreeSet<(&'static str, &'static str)>> =
        RefCell::new(std::collections::BTreeSet::new());
}
pub struct Scope;
pub fn enter(method: &'static str, targets: &'static [&'static str], label: String) -> Scope {
    let label: String = label.escape_default().to_string().chars().take(60).collect();
    eprintln!("K_ENTER {method} {label}");
    STACK.with(|s| s.borrow_mut().push(Frame { method, targets, label, hit: false }));
    Scope
}
impl Drop for Scope {
    fn drop(&mut self) {
        let frame = STACK.with(|s| s.borrow_mut().pop()).unwrap();
        // A panic is compared as a result by the vectors; it is not a return.
        if !frame.hit && !frame.targets.is_empty() && !std::thread::panicking() {
            eprintln!("K_MISSING {} {}", frame.method, frame.label);
        }
    }
}
pub fn returned(function: &'static str) {
    STACK.with(|s| {
        for frame in s.borrow_mut().iter_mut() {
            if frame.targets.contains(&function) {
                frame.hit = true;
            }
            if SEEN.with(|set| set.borrow_mut().insert((frame.method, function))) {
                eprintln!("K_RETURN {} {function}", frame.method);
            }
        }
    });
}
// With ORACLE_PERTURB=method (or method<TAB>branch label), every K return
// inside that entry is altered: the scalar result and each slice K wrote.
// An entry whose answer depends on K then answers differently or fails; one
// that calls K and returns another answer does not, and the probe refuses it.
pub trait Perturb {
    fn perturb(&mut self);
}
impl Perturb for bool {
    fn perturb(&mut self) {
        *self = !*self
    }
}
macro_rules! integers {
    ($($t:ty),*) => {$(impl Perturb for $t {
        fn perturb(&mut self) {
            *self = self.wrapping_add(1)
        }
    })*};
}
integers!(u8, u32, u64, i32, i64);
impl Perturb for f64 {
    fn perturb(&mut self) {
        *self = -*self - 1.0
    }
}
impl<T: Perturb> Perturb for [T] {
    fn perturb(&mut self) {
        for x in self {
            x.perturb()
        }
    }
}
pub fn perturbed(function: &'static str) -> bool {
    let Ok(spec) = std::env::var("ORACLE_PERTURB") else {
        return false;
    };
    let (key, label) = match spec.split_once('\t') {
        Some((k, l)) => (k, Some(l)),
        None => (spec.as_str(), None),
    };
    STACK.with(|s| {
        s.borrow().iter().any(|f| {
            f.method == key && f.targets.contains(&function) && label.map_or(true, |l| l == f.label)
        })
    })
}
