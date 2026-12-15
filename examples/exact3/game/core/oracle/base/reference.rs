// Test-only oracle. All shipping behavior comes from the pinned game workspace.
use exact_game_core::{Game, Identity, Input, Registration, Sim, Tick, World};
use std::io::{BufWriter, Write};

mod addresses;
#[cfg(with_k)]
mod bench;
#[cfg(with_k)]
mod k {
    include!(env!("GC_ABI"));
}

struct Garden;
impl Game for Garden {
    type Args = ();
    fn registration() -> Registration {
        Registration::new()
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

fn growth(out: &mut impl Write) {
    for seed in [1, 0, u64::MAX, 0x984f_2df4_c469_5117] {
        let mut sim = Sim::new::<Garden>((), seed, Identity::default()).unwrap();
        for now in 0..60_u64 {
            sim.edit(|world| {
                assert_eq!(world.tick(), Tick(now));
                let mut check = |at, index| {
                    let expected = world.roll_n_at(Tick(at), at, "growth", index);
                    if at == now {
                        assert_eq!(expected, world.roll_n(at, "growth", index));
                    }
                    #[cfg(with_k)]
                    assert_eq!(k::gc_growth(seed, now, at, index).unwrap(), expected);
                    writeln!(out, "g {seed} {now} {at} {index} {expected}").unwrap();
                };
                for index in [0, 1, u32::MAX] {
                    check(now, index);
                    check(u64::MAX, index);
                    if (now + 1) % 20 == 0 {
                        for at in now + 1 - 20..=now {
                            check(at, index);
                        }
                    }
                }
            });
            sim.step(1);
        }
    }
}

fn main() {
    #[cfg(with_k)]
    let args: Vec<_> = std::env::args().collect();
    #[cfg(with_k)]
    if args.len() == 3 {
        return bench::measure(&args[1], &args[2]);
    }
    let mut out = BufWriter::new(std::io::stdout().lock());
    growth(&mut out);
    addresses::addresses(&mut out);
}
