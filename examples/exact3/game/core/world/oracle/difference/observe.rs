use exact_game_core::*;
use std::cell::Cell;
use std::io::Write;

#[derive(Clone, Copy, Data)]
struct Value {
    x: u64,
}

components! { resources: [Value] }

thread_local! { static CALLS: Cell<u32> = const { Cell::new(0) }; }

impl PagedResource for Value {
    fn paged_hash(&self, _: bool) -> u64 {
        self.x
    }
    fn paged_difference(&self, other: &Self) -> Option<PagedDifference> {
        CALLS.set(CALLS.get() + 1);
        (self.x != other.x).then(|| PagedDifference {
            field: vec![0],
            a: self.x.to_string(),
            b: other.x.to_string(),
        })
    }
}

struct Probe;

impl Game for Probe {
    type Args = ();
    fn registration() -> Registration { Registration::new().list(list()).paged::<Value>() }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

fn observe(a: &Sim, b: &Sim, has_a: bool, has_b: bool) {
    let identity = |s: &Sim, present: bool| {
        if present { std::ptr::from_ref(&*s.world().resource::<Value>()).addr() } else { 0 }
    };
    let left = identity(a, has_a);
    let right = identity(b, has_b);
    CALLS.set(0);
    let change = a.first_difference(b).unwrap();
    let calls = CALLS.get();
    let output = match change {
        None => "-".to_owned(),
        Some(d) => {
            assert_eq!(d.field, if calls == 0 { vec![] } else { vec![0] });
            format!("{} {}", d.a, d.b)
        }
    };
    let mut f = std::fs::OpenOptions::new().create(true).append(true)
        .open("differences.txt").unwrap();
    let x = u32::from(left != 0);
    let y = if right == 0 { 0 } else if left == right { 1 } else { 2 };
    writeln!(f, "{x} {y} {calls} {output}").unwrap();
}

#[test]
fn retained_slots() {
    let mut sim = Sim::new::<Probe>((), 42, Identity::default()).unwrap();
    sim.hold_confirmation();
    let empty = sim.checkpoint().open();
    observe(&empty, &sim, false, false);
    sim.edit(|w| w.insert_resource(Value { x: 8 }));
    let shared = sim.checkpoint().open();
    observe(&shared, &sim, true, true);
    observe(&sim, &empty, true, false);
    observe(&empty, &sim, false, true);
    sim.edit(|w| w.insert_resource(Value { x: 8 }));
    observe(&sim, &shared, true, true);
    for x in [9, u64::MAX, 0, 8] {
        sim.edit(|w| w.resource_mut::<Value>().x = x);
        observe(&sim, &shared, true, true);
        observe(&shared, &sim, true, true);
    }
}
