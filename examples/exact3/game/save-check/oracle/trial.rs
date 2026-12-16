use exact_game_core::*;
use exact_game_save_check::{check, Fixture};
struct GameCase;
impl Game for GameCase {
    type Args = u32;
    fn registration() -> Registration {
        Registration::new().continues(
            Identity {
                logic: 3,
                content: 1,
            },
            Identity {
                logic: 1,
                content: 1,
            },
            vec![],
        )
    }
    fn setup(_: &mut World, _: &u32) {}
    fn tick(_: &mut World, _: &Input, _: &u32) {}
}

pub fn trial() -> Result<(), String> {
    let save = Sim::new::<GameCase>(
        5,
        0,
        Identity {
            logic: 1,
            content: 2,
        },
    )
    .unwrap()
    .save();
    let (sim, report) = Sim::load_reported::<GameCase>(&save).unwrap();
    check::<GameCase>(
        &[Fixture {
            save: &save,
            report,
            drive: |_| {},
            hash: sim.hash(),
        }],
        None,
    )
}
