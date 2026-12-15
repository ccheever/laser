// Inject the saved component in setup, then run the actual game tick.
use exact_game_core::{math::Pose, *};
use exact_game_starter_2d::{Args, Marker, TheGame, IDENTITY, SEED};

struct Saved<const AT: i32, const TARGET: i32>;
impl<const AT: i32, const TARGET: i32> Game for Saved<AT, TARGET> {
    type Args = Args;
    fn registration() -> Registration {
        TheGame::registration()
    }
    fn setup(w: &mut World, _: &Args) {
        w.spawn((
            Marker {
                at: AT,
                target: TARGET,
            },
            Transform(Pose::IDENTITY),
        ));
    }
    fn tick(w: &mut World, input: &Input, args: &Args) {
        TheGame::tick(w, input, args)
    }
}

fn check<const AT: i32, const TARGET: i32>(stride: u8, right: bool, expected: (i32, i32)) {
    let mut sim = Sim::new::<Saved<AT, TARGET>>(
        Args {
            stride,
            paused: false,
        },
        SEED,
        IDENTITY,
    )
    .unwrap();
    if right {
        sim.input(InputEvent {
            at: sim.tick(),
            player: Player(0),
            kind: InputKind::Pressed("right".into()),
        })
        .unwrap();
    }
    sim.step(1);
    let read = sim.world();
    let marker = *read.query::<&Marker>().iter().next().unwrap().1;
    let x = read
        .query::<&Transform>()
        .iter()
        .next()
        .unwrap()
        .1
         .0
        .translation
        .x;
    assert_eq!((marker.at, marker.target), expected);
    assert_eq!(x.to_bits(), (expected.0 as f32 / 64.0).to_bits());
}

#[test]
#[cfg_attr(
    debug_assertions,
    should_panic(expected = "attempt to subtract with overflow")
)]
fn saved_subtraction() {
    check::<{ i32::MIN }, 0>(4, false, (2147483644, 0));
}

#[test]
#[cfg_attr(
    debug_assertions,
    should_panic(expected = "attempt to add with overflow")
)]
fn saved_addition() {
    check::<0, { i32::MAX }>(1, true, (-4, -160));
}
