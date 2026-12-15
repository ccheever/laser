use exact_game_core::*;
use exact_game_starter_2d::*;
fn main() {
    let mut sim = Sim::new::<TheGame>(Args::default(), SEED, IDENTITY).unwrap();
    let start = std::time::Instant::now();
    for i in 0..200 {
        let keys = ["left", "right"];
        for kind in [
            InputKind::Pressed(keys[i % 2].into()),
            InputKind::Released(keys[1 - i % 2].into()),
        ] {
            sim.input(InputEvent {
                at: sim.tick(),
                player: Player(0),
                kind,
            })
            .unwrap();
        }
        sim.step(80);
    }
    println!("{} {}", start.elapsed().as_nanos(), sim.hash());
}
