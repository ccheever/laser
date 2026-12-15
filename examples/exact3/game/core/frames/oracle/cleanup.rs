// Execute the stock cleanup loop over instrumented buffers in one scope.
use std::cell::RefCell;
thread_local! { static TRACE: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) }; }
fn mark(action: u8) {
    TRACE.with(|t| t.borrow_mut().push(action));
}
struct Value;
impl Value {
    fn clear(&mut self) {
        mark(1);
    }
}
struct Spare;
impl Drop for Spare {
    fn drop(&mut self) {
        mark(2);
    }
}
struct Resolved {
    spare: Option<Spare>,
}
struct Run {
    rows: Vec<((), Value, Resolved)>,
    used: usize,
    live: bool,
    drops: bool,
}
struct Stages(Run);
impl std::ops::Index<usize> for Stages {
    type Output = Run;
    fn index(&self, i: usize) -> &Run {
        assert_eq!(i, 0);
        &self.0
    }
}
impl std::ops::IndexMut<usize> for Stages {
    fn index_mut(&mut self, i: usize) -> &mut Run {
        assert_eq!(i, 0);
        &mut self.0
    }
}
impl Stages {
    fn release(&mut self, i: usize) {
        assert_eq!(i, 0);
        mark(5);
    }
}
struct Scopes {
    staging: Stages,
    active: Vec<usize>,
}
fn contract<T>(_: &mut Vec<T>, _: usize) {
    mark(4);
}
impl Scopes {
    fn clean(&mut self, drops: bool, spares: bool, retain: bool) {
        // LOOP
    }
}
fn main() {
    for flags in 0..64 {
        for n in 0..4 {
            let rows = (0..n)
                .map(|_| ((), Value, Resolved { spare: Some(Spare) }))
                .collect();
            let run = Run {
                rows,
                used: n,
                live: flags & 32 != 0,
                drops: flags & 2 != 0,
            };
            let mut s = Scopes {
                staging: Stages(run),
                active: vec![0],
            };
            TRACE.with(|t| t.borrow_mut().clear());
            s.clean(
                flags & 1 != 0 && flags & 4 == 0,
                flags & 8 != 0,
                flags & 16 != 0,
            );
            assert!(s.active.is_empty());
            TRACE.with(|t| {
                println!(
                    "{flags} {n} {} {:?}",
                    u8::from(s.staging[0].drops),
                    t.borrow()
                )
            });
        }
    }
}
