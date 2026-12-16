// These run against the same adapted sources as Cargo, with an
// independently switchable early return in each generated binding.
mod scratch;
mod scratch_boundaries;
mod staged;
mod boundary;
mod lending;
mod roll_at;
mod difference;
mod twins;

#[test]
fn clock_keys_and_codec() {
    use exact_game_core::*;
    use twins::{Layout, Twins};
    let mut sim = Sim::new::<Twins<true>>(Layout::of(513, false, false), 5, Identity::default()).unwrap();
    sim.edit(|world| {
        assert_eq!(world.tick(), Tick(0));
        assert_eq!(world.hz(), 60);
        assert_eq!(world.dt(), 1.0 / 60.0);
        let e = Entity { index: 4, generation: 0 };
        assert_eq!(world.roll(e, "first"), world.roll_at(Tick(0), e, "first"));
        assert_eq!(world.roll_n("apple", "first", 3), world.roll_n_at(Tick(0), "apple", "first", 3));
    });
    sim.step(1);
    let bytes = sim.save();
    assert!(bytes.len() < sim.save_uncompressed().len());
    let opened = Sim::load::<Twins<true>>(&bytes).unwrap();
    assert_eq!(opened.hash(), sim.hash());
    assert_eq!(opened.save(), bytes);
}

mod emission;
#[test]
fn emission_admission() {
    assert_eq!(emission::observe(), include_str!("emissions.txt"));
}

mod resource_text;
#[test]
fn resource_refusals() {
    assert_eq!(resource_text::observe(), include_str!("reasons.txt"));
}

mod missing;
#[test]
fn required_components() {
    assert_eq!(missing::observe(), include_str!("missing.txt"));
}

mod recursive;
#[test]
fn nested_scratch() {
    assert_eq!(recursive::observe(), include_str!("busy.txt"));
}

mod pending_breaks;
#[test]
fn break_publication() {
    assert_eq!(pending_breaks::observe(), include_str!("pending_breaks.txt"));
}

mod ordinals;
#[test]
fn staging_ordinals() {
    assert_eq!(ordinals::observe(), include_str!("ordinals.txt"));
}

mod propagation;
#[test]
fn pose_revision() {
    propagation::observe();
}

mod staging_keys;
#[test]
fn staging_keys() {
    assert_eq!(staging_keys::observe(), include_str!("staging_keys.txt"));
}

#[test]
fn scratch_epochs() {
    assert_eq!(exact_game_core::observe_epoch(), include_str!("epochs.txt"));
}

mod clone_failure;
#[test]
fn failed_clone() {
    assert_eq!(clone_failure::observe(), include_str!("clone_failure.txt"));
}

mod cells;
#[test]
fn resource_cells() {
    assert_eq!(cells::observe(), include_str!("cells.txt"));
}

mod seals;
#[test]
fn resource_seals() {
    assert_eq!(seals::observe(), include_str!("seals.txt"));
}

mod break_pages;
#[test]
fn paged_breaks() {
    assert_eq!(break_pages::observe(), include_str!("break_pages.txt"));
}
