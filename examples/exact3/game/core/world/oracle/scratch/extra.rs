use exact_game_core::*;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[derive(Default)]
struct A(Vec<u64>);
impl Scratch for A { fn clear(&mut self) { self.0.clear(); } }
#[derive(Default)]
struct B(usize);
impl Scratch for B { fn clear(&mut self) { self.0 = 0; } }

struct ScratchGame;
impl Game for ScratchGame {
    type Args = ();
    fn registration() -> Registration { Registration::new() }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

#[test]
fn scratch_nested_seed() {
    let mut sim = Sim::new::<ScratchGame>((), 42, Identity::default()).unwrap();
    let mut seed = 43u32;
    for _ in 0..32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        if seed & 3 == 2 { sim.inject(Fault::FreshScratch); }
        sim.edit(|w| {
            for i in 0..(1 + seed % 4) {
                w.with_scratch::<A, _>(|w, a| {
                    assert_eq!(a.0.len(), i as usize);
                    a.0.push(i as u64);
                    if seed & 4 != 0 {
                        w.with_scratch::<B, _>(|w,b| {
                            b.0 += 1;
                            assert!(catch_unwind(AssertUnwindSafe(|| {
                                w.with_scratch::<A,_>(|_,_| ());
                            })).is_err());
                        });
                    }
                });
            }
        });
    }
}
