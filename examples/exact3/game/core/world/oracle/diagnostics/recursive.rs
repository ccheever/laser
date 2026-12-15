// Compile under the same crate and module names in both observers.
use exact_game_core::*;
use std::fmt::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};

struct Sample;
impl Game for Sample {
    type Args = ();
    fn registration() -> Registration { Registration::new() }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

#[derive(Default)]
struct Buffer<T>(Vec<T>);
impl<T: Default + 'static> Scratch for Buffer<T> {
    fn clear(&mut self) { self.0.clear(); }
}

fn probe<T: Default + 'static>(world: &mut World, out: &mut String) {
    world.with_scratch::<Buffer<T>, _>(|world, outer| {
        assert!(outer.0.is_empty());
        outer.0.push(T::default());
        let err = catch_unwind(AssertUnwindSafe(|| {
            world.with_scratch::<Buffer<T>, _>(|_, _| ());
        })).expect_err("nested borrow accepted");
        let text = err.downcast_ref::<String>().unwrap();
        writeln!(out, "{}\t{text}", std::any::type_name::<Buffer<T>>()).unwrap();
        assert_eq!(outer.0.len(), 1);
        outer.0.push(T::default());
    });
    world.with_scratch::<Buffer<T>, _>(|_, again| assert_eq!(again.0.len(), 2));
}

pub fn observe() -> String {
    let mut sim = Sim::new::<Sample>((), 42, Identity::default()).unwrap();
    let mut out = String::new();
    sim.edit(|world| {
        probe::<u8>(world, &mut out);
        probe::<(Option<u32>, [u64; 17])>(world, &mut out);
        probe::<Vec<(String, Vec<Option<usize>>)>>(world, &mut out);
    });
    out
}
