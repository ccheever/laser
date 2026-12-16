include!("held.rs");

fn sample(sim: &mut Sim) {
    let count = sim.held_moves().len();
    let mut ids = 0u64;
    for movement in sim.held_moves() {
        let (_, p) = movement.kind.pointer_sample().unwrap();
        ids = ids * 32 + p.position[0] as u64;
    }
    for value in [count as u64, ids, u64::from(sim.input_waits())] {
        println!("{value}");
    }
}
fn main() {
    for phase in [PointerPhase::Move, PointerPhase::Up, PointerPhase::Cancel] {
        let mut sim = Sim::new::<Trails>((), 3, Identity::default()).unwrap();
        sim.hold_confirmation();
        sim.input(pointer(0, PointerPhase::Down, 1)).unwrap();
        sim.step(1);
        sample(&mut sim);
        sim.held_moves().push(pointer(1, PointerPhase::Move, 9));
        let mut other = pointer(1, PointerPhase::Move, 4);
        other.player = Player(1);
        sim.held_moves().push(other);
        sample(&mut sim);
        let point = sim.checkpoint();
        sim.held_moves().reverse();
        sample(&mut sim);
        sim.input(pointer(1, phase, 10)).unwrap();
        sample(&mut sim);
        let taken = std::mem::take(sim.held_moves());
        sample(&mut sim);
        *sim.held_moves() = taken;
        sample(&mut sim);
        sim.restore(&point).unwrap();
        sample(&mut sim);
        sim.held_moves().clear();
        sample(&mut sim);
    }
}
