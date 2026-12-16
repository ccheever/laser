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
// With ORACLE_PERTURB=method (or method<TAB>branch label), each K return
// inside that entry is replaced by another answer K gave: the first return of
// the same K function in the run, its scalar result and every slice it wrote.
// That answer is well formed, so an adapter that returns what K says answers
// differently and still exits normally; one that calls K and returns another
// answer answers the same, and the probe refuses it. A slice shorter than
// the recorded one takes its prefix.
pub trait Answer {
    fn save(&self) -> Vec<u8>;
    fn load(&mut self, b: &[u8]);
    fn alter(&mut self);
}
impl Answer for bool {
    fn save(&self) -> Vec<u8> {
        vec![*self as u8]
    }
    fn alter(&mut self) {
        *self = !*self
    }
    fn load(&mut self, b: &[u8]) {
        *self = b[0] != 0
    }
}
macro_rules! scalars {
    ($($t:ty),*) => {$(impl Answer for $t {
        fn save(&self) -> Vec<u8> {
            self.to_le_bytes().to_vec()
        }
        fn load(&mut self, b: &[u8]) {
            *self = <$t>::from_le_bytes(b.try_into().unwrap())
        }
        fn alter(&mut self) {
            *self = <$t>::from_le_bytes(self.to_le_bytes().map(|x| x ^ 0x5a))
        }
    })*};
}
scalars!(u8, u32, u64, i32, i64, f64);
pub struct Slice<'a, T>(pub &'a mut [T]);
impl<T: Answer + Copy> Answer for Slice<'_, T> {
    fn save(&self) -> Vec<u8> {
        let mut v = (self.0.len() as u64).to_le_bytes().to_vec();
        for x in self.0.iter() {
            v.extend(x.save())
        }
        v
    }
    fn load(&mut self, b: &[u8]) {
        let n = u64::from_le_bytes(b[..8].try_into().unwrap()) as usize;
        let w = (b.len() - 8) / n.max(1);
        for (i, x) in self.0.iter_mut().take(n).enumerate() {
            x.load(&b[8 + i * w..8 + (i + 1) * w])
        }
    }
    fn alter(&mut self) {
        for x in self.0.iter_mut() {
            x.alter()
        }
    }
}
thread_local! {
    static FIRST: RefCell<std::collections::HashMap<&'static str, Vec<Vec<u8>>>> =
        RefCell::new(std::collections::HashMap::new());
}
fn in_scope(function: &'static str) -> bool {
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
pub fn answer(function: &'static str, parts: &mut [&mut dyn Answer]) {
    if std::env::var_os("ORACLE_PERTURB").is_none() {
        return;
    }
    // A K function with one constant answer has no other answer to give:
    // with ORACLE_PERTURB_MODE=alter its bytes are altered instead.
    if std::env::var("ORACLE_PERTURB_MODE").as_deref() == Ok("alter") {
        if in_scope(function) {
            for part in parts.iter_mut() {
                part.alter()
            }
        }
        return;
    }
    let first = FIRST.with(|f| f.borrow().get(function).cloned());
    match first {
        None => FIRST.with(|f| {
            f.borrow_mut().insert(function, parts.iter().map(|p| p.save()).collect());
        }),
        Some(saved) if in_scope(function) => {
            // Say when the recorded answer differs from K's own, so an
            // unchanged result is known to ignore K and not a constant.
            if parts.iter().zip(&saved).any(|(part, bytes)| part.save() != *bytes) {
                eprintln!("K_SWAP_DIFFERS {function}");
            }
            for (part, bytes) in parts.iter_mut().zip(&saved) {
                part.load(bytes)
            }
        }
        Some(_) => {}
    }
}
