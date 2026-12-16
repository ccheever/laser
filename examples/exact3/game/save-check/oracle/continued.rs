// Fixed saves shared by the Rust capture and the linked differential.
use super::Plain;
use exact_game_core::*;
use exact_game_save_check::Fixture;

pub struct Continued;
const OLD: Identity = Identity {
    logic: 1,
    content: 1,
};
const NOW: Identity = Identity {
    logic: 3,
    content: 1,
};
impl Game for Continued {
    type Args = u32;
    fn registration() -> Registration {
        Registration::new().continues(NOW, OLD, vec![])
    }
    fn setup(_: &mut World, _: &u32) {}
    fn tick(_: &mut World, _: &Input, _: &u32) {}
}

pub fn cases(mut run: impl FnMut(&[Fixture<'_>]) -> Result<(), String>) {
    let ids = [
        (1, 2),
        (2, 1),
        (2, 2),
        (1, 1),
        (1, 1 + (1 << 32)),
        (1 + (1 << 32), 1),
        (1, u64::MAX),
        (0, 1),
    ];
    let saves: Vec<_> = ids
        .iter()
        .map(|&(logic, content)| {
            Sim::new::<Plain>(5, 0, Identity { logic, content })
                .unwrap()
                .save()
        })
        .collect();
    let fixtures: Vec<_> = saves
        .iter()
        .map(|save| {
            let (sim, report) = Sim::load_reported::<Continued>(save).unwrap();
            Fixture {
                save,
                report,
                drive: |_| {},
                hash: sim.hash(),
            }
        })
        .collect();
    // Two different fixtures cannot supply half an identity each.
    for indices in [
        &[0usize][..],
        &[1],
        &[2],
        &[4],
        &[5],
        &[6],
        &[7],
        &[0, 1],
        &[3],
        &[0, 3],
        &[3, 1],
    ] {
        let batch: Vec<_> = indices.iter().map(|&i| fixtures[i].clone()).collect();
        let result = run(&batch);
        if indices.contains(&3) {
            result.unwrap();
        } else {
            assert_eq!(result.unwrap_err(), "continued identity Identity { logic: 1, content: 1 } has no kept save; add a fixture with its drive and hash");
        }
    }
}
