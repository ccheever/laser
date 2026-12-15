use exact_game_core::*;
use std::fmt::Write;

#[derive(Clone, Copy, Data)]
struct Counter(u32);
components! { resources: [Counter] }

struct Sample;
impl Game for Sample {
    type Args = ();
    fn registration() -> Registration { Registration::new().list(list()) }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

pub fn observe() -> String {
    let mut out = String::new();
    let mut sim = Sim::new::<Sample>((), 19, Identity::default()).unwrap();
    sim.hold_confirmation();
    let empty = sim.checkpoint();
    let mut saved = sim.checkpoint();
    let mut previous = false;
    let mut seed = 98434_u32;
    for i in 0..96 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut op = if i < 17 { [0,1,1,3,2,0,4,4,5,0,4,2,5,3,1,4,0][i] } else { (seed>>16)%6 };
        if op == 2 && !previous { op = 1; }
        let next = if i==1 { 0 } else if i==2 { u32::MAX } else { seed };
        match op {
            0 => (),
            1 => sim.edit(|world| world.insert_resource(Counter(next))),
            2 => sim.edit(|world| world.resource_mut::<Counter>().0 = next),
            3 => saved = sim.checkpoint(),
            4 => sim.restore(&saved).unwrap(),
            5 => sim.restore(&empty).unwrap(),
            _ => unreachable!(),
        }
        let (live, bytes, digest) = sim.edit(|w| w.cell_probe::<Counter>());
        previous = live;
        if live {
            let value = sim.world().resource::<Counter>().0;
            assert_eq!(bytes.len(), 5);
            assert_eq!(value.to_le_bytes(), bytes[1..]);
        } else {
            assert_eq!(bytes.len(), 1);
        }
        write!(out, "{op} {next} {} {digest} ", u8::from(live)).unwrap();
        for byte in bytes { write!(out, "{byte:02x}").unwrap(); }
        out.push('\n');
    }
    out
}
