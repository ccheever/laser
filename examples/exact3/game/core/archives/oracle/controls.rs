// Run exactly the same calls against the stock crate and against a copy
// of the adapter with one selected native call bypassed.
#[cfg(backend)]
use backend as core_game;
use core_game::{
    AutosaveTracker, BackgroundSaver, Game, Identity, Input, Registration, Sim, World,
};
#[cfg(exact_game_core)]
use exact_game_core as core_game;
use exact_game_durable::{FaultStore, Refusal};
struct Empty;
impl Game for Empty {
    type Args = u32;
    fn registration() -> Registration {
        Registration::new()
    }
    fn setup(_: &mut World, _: &u32) {}
    fn tick(_: &mut World, _: &Input, _: &u32) {}
}
fn main() {
    let mut sim = Sim::new::<Empty>(
        1,
        2,
        Identity {
            logic: 9,
            content: 7,
        },
    )
    .unwrap();
    sim.step(3);
    let s = sim.freeze();
    println!(
        "{:?} {:?} {:?} {:?}",
        s.identity(),
        s.tick(),
        s.uncompressed_bytes(),
        s.to_save_bytes()
    );
    println!("{:?}", core_game::compact_save(s.uncompressed_bytes()));
    println!("{:?}", s.open::<Empty>().unwrap().tick());
    let f = sim.freeze_with_content(vec![(2, vec![3, 4])]);
    println!("{:?} {:?}", f.tick(), f.supplied_content());
    let opened = f.open_with_content::<Empty>(|data| {
        println!("{data:?}");
        Default::default()
    });
    println!("{}", opened.is_ok());
    for e in [
        core_game::AutosaveError::InvalidPrefix,
        core_game::AutosaveError::NoCommittedRoot,
        core_game::AutosaveError::StaleHistory,
        core_game::AutosaveError::Store(Refusal::Name),
        core_game::AutosaveError::Decode(core_game::data::DecodeError::End { at: 4 }),
        core_game::AutosaveError::Corrupt("bad"),
    ] {
        println!("{e}");
    }
    let mut store = FaultStore::default();
    println!("{:?}", AutosaveTracker::new("!").err());
    let mut t = AutosaveTracker::new("x").unwrap();
    println!("{} {}", t.reclaim_owed(), t.is_uncertain());
    let d = t.capture_delta(&sim);
    println!(
        "{:?} {} {}",
        d.captured_revision(),
        d.spans_encoded(),
        d.rows_encoded()
    );
    println!("{:?}", t.commit(&mut store, d));
    println!("{:?}", core_game::assemble_autosave(&store, "x"));
    let mut t = AutosaveTracker::open("x", &store).unwrap();
    println!("{}", t.adopt_loaded_sim(&sim));
    let old = t.capture_delta(&sim);
    t.invalidate_history();
    println!("{:?}", t.commit(&mut store, old));
    let bg = BackgroundSaver::spawn(FaultStore::default());
    bg.submit_keep("y", s);
    println!("{:?}", bg.flush());
    println!("{:?}", bg.poll_status());
    bg.submit_put_raw("x", vec![5]);
    println!("{:?}", bg.flush());
    bg.submit_update("x", None, |bytes| {
        if bytes == Some(vec![5]) {
            Ok(Some(vec![4]))
        } else {
            Err(Refusal::Name)
        }
    });
    println!("{:?}", bg.flush());
    bg.submit_drop("x");
    println!("{:?}", bg.flush());
    bg.submit_update("x", None, |bytes| {
        if bytes.is_none() {
            Err(Refusal::Fault)
        } else {
            Err(Refusal::Name)
        }
    });
    println!("{:?}", bg.flush());
    println!("{:?}", bg.poll_status());
}
