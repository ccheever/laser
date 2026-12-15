use exact_game_core::*;
use std::cell::Cell;
use std::fmt::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};

thread_local! {
    static FAIL: Cell<bool> = const { Cell::new(false) };
    static COPIES: Cell<u32> = const { Cell::new(0) };
}

#[derive(Data)]
struct Fragile(u32, #[data(owned)] String);

impl Clone for Fragile {
    fn clone(&self) -> Self {
        COPIES.set(COPIES.get()+1);
        if FAIL.replace(false) { panic!("clone cancelled"); }
        Self(self.0,self.1.clone())
    }
}
components! { resources: [Fragile] }

struct Sample;
impl Game for Sample {
    type Args = ();
    fn registration() -> Registration { Registration::new().list(list()) }
    fn setup(w: &mut World, _: &()) { w.insert_resource(Fragile(12, "owned".into())); }
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

pub fn observe() -> String {
    let mut sim = Sim::new::<Sample>((), 23, Identity::default()).unwrap();
    sim.hold_confirmation();
    let mut out = String::new();
    for round in 0..3 {
        let checkpoint = sim.checkpoint();
        sim.edit(|world| {
            let original = world.resource::<Fragile>().0;
            COPIES.set(0);
            FAIL.set(true);
            for phase in 0..2 {
                let mut held = world.resource_mut::<Fragile>();
                for i in 0..3 {
                    let replacement = 100 + 10*round + i;
                    let result = catch_unwind(AssertUnwindSafe(|| held.0 = replacement));
                    let detail = match result {
                        Ok(()) => "-".to_owned(),
                        Err(payload) => {
                            if let Some(text) = payload.downcast_ref::<String>() {
                                format!("s{text}")
                            } else {
                                format!("b{}", payload.downcast_ref::<&str>().unwrap())
                            }
                        }
                    };
                    writeln!(out, "{phase} {i} {original} {replacement} {} {} {detail}", held.0, COPIES.get()).unwrap();
                }
            }
        });
        let saved = checkpoint.open();
        assert_eq!(saved.world().resource::<Fragile>().0, if round == 0 { 12 } else { 92 + 10*round });
    }
    out
}
