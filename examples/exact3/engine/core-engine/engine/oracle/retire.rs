// The viewport combiner is supplied verbatim from the source pin.
use std::cell::Cell;
use std::rc::Rc;
type LayoutRetirement = Box<dyn FnMut() -> bool>;

// AFTER

#[derive(Default, Clone)]
struct Tape(Rc<Cell<u32>>);
impl Tape {
    fn note(&self, n: u32) {
        self.0.set(self.0.get() * 8 + n);
    }
    fn queue(&self, code: u32, mut waits: u32) -> LayoutRetirement {
        let tape = self.clone();
        Box::new(move || {
            tape.note(code);
            let ready = waits == 0;
            waits = waits.saturating_sub(1);
            ready
        })
    }
}
struct Session {
    queue: Option<LayoutRetirement>,
    tape: Tape,
}
impl Session {
    fn take_layout_retirement(&mut self) -> Option<LayoutRetirement> {
        self.tape.note(3);
        self.queue.take()
    }
}
impl Drop for Session {
    fn drop(&mut self) { self.tape.note(4); }
}
struct Probe {
    session: Option<Session>,
    closed: Option<LayoutRetirement>,
    retired: bool,
}
impl Probe {
    // PINNED_METHODS
}

fn main() {
    for flags in 0..8 {
        for first in 0..4 {
            for next in 0..4 {
                let tape = Tape::default();
                let mut probe = Probe {
                    session: (flags & 1 != 0).then(|| Session {
                        queue: (flags & 2 != 0).then(|| tape.queue(2, next)),
                        tape: tape.clone(),
                    }),
                    closed: (flags & 4 != 0).then(|| tape.queue(1, first)),
                    retired: false,
                };
                let mut rows = vec![flags, first, next];
                let mut done = 0;
                for _ in 0..9 {
                    let result = probe.retire_step();
                    assert!(probe.retired && probe.session.is_none());
                    rows.push(tape.0.replace(0));
                    rows.push(u32::from(result) + u32::from(probe.closed.is_some()) * 2);
                    done += u32::from(result);
                    if done == 2 { break; }
                }
                assert_eq!(done, 2);
                println!("{rows:?}");
            }
        }
    }
}
