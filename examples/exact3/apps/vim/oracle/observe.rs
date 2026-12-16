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
// inside that entry is replaced by another answer K gave earlier in the run
// to the same K function: its scalar result and every slice it wrote, taking
// the first earlier answer that differs and fits this call's slices.
// That answer is well formed, so an adapter that returns what K says answers
// differently and still exits normally; one that calls K and returns another
// answer answers the same, and the probe refuses it. A slice shorter than
// the recorded one takes its prefix.
pub trait Answer {
    fn save(&self) -> Vec<u8>;
    fn load(&mut self, b: &[u8]);
    fn alter(&mut self);
    fn fits(&self, _b: &[u8]) -> bool {
        true
    }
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
// A slice is saved without its trailing zero elements, so two answers that
// differ only in the room lent for them are the same answer. Loading one
// writes it and clears the rest of the slice.
pub struct Slice<'a, T>(pub &'a mut [T]);
impl<T: Answer + Copy + Default + PartialEq> Answer for Slice<'_, T> {
    fn save(&self) -> Vec<u8> {
        let zero = T::default();
        let n = self.0.iter().rposition(|x| *x != zero).map_or(0, |i| i + 1);
        let mut v = (n as u64).to_le_bytes().to_vec();
        for x in &self.0[..n] {
            v.extend(x.save())
        }
        v
    }
    fn load(&mut self, b: &[u8]) {
        let n = u64::from_le_bytes(b[..8].try_into().unwrap()) as usize;
        let w = (b.len() - 8) / n.max(1);
        for (i, x) in self.0.iter_mut().enumerate() {
            if i < n {
                x.load(&b[8 + i * w..8 + (i + 1) * w])
            } else {
                *x = T::default()
            }
        }
    }
    fn alter(&mut self) {
        for x in self.0.iter_mut() {
            x.alter()
        }
    }
    fn fits(&self, b: &[u8]) -> bool {
        u64::from_le_bytes(b[..8].try_into().unwrap()) as usize <= self.0.len()
    }
}
// With ORACLE_PERTURB_ONLY=n only the n-th K return in scope that has
// another answer to take is replaced, so a state machine that crashes when
// every step gets another input's answer can still show that one replaced
// step changes what it answers.
fn chosen_return() -> bool {
    thread_local! {
        static COUNT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }
    let Some(n) = std::env::var("ORACLE_PERTURB_ONLY").ok().and_then(|n| n.parse::<usize>().ok()) else {
        return true;
    };
    COUNT.with(|c| {
        c.set(c.get() + 1);
        c.get() == n
    })
}
thread_local! {
    static SEEN_ANSWERS: RefCell<std::collections::HashMap<&'static str, Vec<Vec<Vec<u8>>>>> =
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
    // Keep up to 32 distinct answers of each K function, in run order.
    let own: Vec<Vec<u8>> = parts.iter().map(|p| p.save()).collect();
    let scope = in_scope(function);
    let chosen = SEEN_ANSWERS.with(|m| {
        let mut m = m.borrow_mut();
        let list = m.entry(function).or_default();
        // Another earlier answer that fits this call's slices, or else any.
        let chosen = if scope {
            let other = |fit: bool| {
                list.iter().find(|a| {
                    **a != own && (!fit || parts.iter().zip(a.iter()).all(|(p, b)| p.fits(b)))
                })
            };
            other(true).or_else(|| other(false)).cloned()
        } else {
            None
        };
        if list.len() < 32 && !list.contains(&own) {
            list.push(own.clone());
        }
        chosen.filter(|_| chosen_return())
    });
    if let Some(answer) = chosen {
        // Say that K's answer was replaced by a different one, so an
        // unchanged result is known to ignore K and not a constant.
        eprintln!("K_SWAP_DIFFERS {function}");
        for (part, bytes) in parts.iter_mut().zip(&answer) {
            part.load(bytes)
        }
    }
}
