use exact_game_core::*;
use std::fmt::Write;

#[derive(Clone, Copy, Data)]
struct Normal(u8);
#[derive(Clone, Copy, Data)]
#[data(name = "seal.Sample")]
struct Sample(u8);
components! { resources: [Normal, Sample] }

struct Example;
impl Game for Example {
    type Args = u8;
    fn registration() -> Registration {
        Registration::new().list(list()).computed::<Sample, u8>(|n| Sample(*n))
    }
    fn setup(w: &mut World, n: &u8) { w.insert_resource(Normal(*n)); }
    fn tick(_: &mut World, _: &Input, _: &u8) {}
}

pub fn observe() -> String {
    let mut trace = String::new();
    for start in [0_u8, 41, 255] {
        for mode in 0..4 {
            for op in 0..5 {
                let mut sim = Sim::new::<Example>(start, 1, Identity::default()).unwrap();
                sim.edit(|w| {
                    let next = start ^ 255;
                    let (result, end) = if mode == 0 {
                        let outcome = w.seal_probe(Normal(next), mode, op);
                        (outcome, w.resource::<Normal>().0)
                    } else {
                        let outcome = w.seal_probe(Sample(next), mode, op);
                        (outcome, w.resource::<Sample>().0)
                    };
                    writeln!(trace, "{start} {mode} {op} {end} {result}").unwrap();
                });
            }
        }
    }
    trace
}
