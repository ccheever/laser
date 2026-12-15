use exact_game_core::*;
use exact_game_core::data::{DecodeError, Reader, Writer};
use std::any::Any;
use std::cell::RefCell;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[derive(Clone, Copy, Data)]
struct Counter(u64);
#[derive(Clone, Copy, Data)]
#[data(name = "game-core.固定")]
struct Constant(u64);

components! { resources: [Counter, Constant] }

mod absent {
    use super::*;
    #[derive(Clone, Copy, Data)]
    pub struct Unlisted(pub u32);
    components! { resources: [Unlisted] }
}

struct Probe;
impl Capability for Probe {
    fn name(&self) -> &'static str { "emission-probe" }
    fn checkpoint(&self) -> Box<dyn Any> { Box::new(()) }
    fn checkpoint_cost(&self) -> Cost { Cost::Bytes(0) }
    fn restore(&mut self, _: &dyn Any) {}
    fn save(&self, _: &mut Writer) {}
    fn load(&mut self, _: &mut Reader) -> Result<(), DecodeError> { Ok(()) }
    fn as_any(&self) -> &dyn Any { self }
    fn as_any_mut(&mut self) -> &mut dyn Any { self }
}

thread_local! { static OBSERVED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) }; }

fn refused(status: u32, write: bool, name: &str, action: impl FnOnce()) {
    let panic = catch_unwind(AssertUnwindSafe(action)).expect_err("access allowed");
    let reason = panic.downcast_ref::<String>().unwrap();
    OBSERVED.with(|rows| rows.borrow_mut().push(format!("{status} {} {name} {reason}", u8::from(write))));
}

struct Sample;
impl Game for Sample {
    type Args = ();
    fn registration() -> Registration {
        Registration::new().list(list()).computed::<Constant, ()>(|_| Constant(42))
            .capability_with_boundary(None, |_| Box::new(Probe), |_, w| {
                refused(3, true, std::any::type_name::<Counter>(), || drop(w.resource_mut::<Counter>()));
                refused(3, true, std::any::type_name::<Constant>(), || drop(w.resource_mut::<Constant>()));
            })
    }
    fn setup(w: &mut World, _: &()) {
        use absent::Unlisted;
        let absent = std::any::type_name::<Unlisted>();
        refused(5, false, absent, || drop(w.try_resource::<Unlisted>()));
        refused(5, false, absent, || drop(w.resource::<Unlisted>()));
        refused(5, true, absent, || drop(w.resource_mut::<Unlisted>()));
        refused(5, true, absent, || w.insert_resource(Unlisted(3)));
        // Supply exactly the name Data.shown passes in release Wasm.
        refused(6, false, absent, || {
            exact_game_store::listed_slot(&[], exact_game_store::ListId(0), 0, "");
        });
        let name = std::any::type_name::<Counter>();
        assert!(w.try_resource::<Counter>().is_none());
        refused(1, false, name, || drop(w.resource::<Counter>()));
        refused(1, true, name, || drop(w.resource_mut::<Counter>()));
        w.insert_resource(Counter(8));
        let read = w.resource::<Counter>();
        refused(2, true, name, || drop(w.resource_mut::<Counter>()));
        drop(read);
        let write = w.resource_mut::<Counter>();
        refused(2, false, name, || drop(w.resource::<Counter>()));
        refused(2, false, name, || drop(w.try_resource::<Counter>()));
        refused(2, true, name, || drop(w.resource_mut::<Counter>()));
        drop(write);
        refused(4, true, "game-core.固定", || drop(w.resource_mut::<Constant>()));
    }
    fn tick(w: &mut World, _: &Input, _: &()) {
        assert_eq!(w.resource::<Counter>().0, 8);
        assert_eq!(w.resource::<Constant>().0, 42);
    }
}

pub fn observe() -> String {
    OBSERVED.with(|rows| rows.borrow_mut().clear());
    let mut sim = Sim::new::<Sample>((), 42, Identity::default()).unwrap();
    sim.step(1);
    OBSERVED.with(|rows| rows.borrow().join("\n") + "\n")
}
