// The recorder appends this to the Signed and Uneven definitions from
// edges.rs. The saved twin is decoded by the real reference loader.
use exact_game_core::*;
use signed::{Lopsided, Signed, Uneven};

fn main() {
    cap_cases();
    bell_cases();
    blob_cases::record_blob();
    let reason = Sim::new::<unread::Blind>((), 0, Identity::default()).err().unwrap();
    assert_eq!(reason, SimError::DerivedReadsNothing { name: "Cache" });
    print!("unread ");
    for byte in reason.to_string().bytes() { print!("{byte:02x}"); }
    println!();
    changes();
    for bits in [0xffc0_0000, 0x7f80_0001, 0x8000_0000, 0, 0xbf80_0000, 0x3f80_0000,
                 0xff80_0000, 0x7f80_0000, 1, 0x8000_0001, 0xff7f_ffff] {
        let mut sim = Sim::new::<Signed>(1.0, 1, Identity::default()).unwrap();
        sim.set_args(f32::from_bits(bits));
        let mut twin = Sim::load::<Signed>(&sim.save()).unwrap();
        let mut signs = vec![];
        let mut digests = vec![];
        for owner in [&mut sim, &mut twin] {
            owner.step(1);
            let mut delivery = Delivery::new(owner.lifetime());
            let out = owner.deliver(&mut delivery, Policy::Live).unwrap();
            let [Outbound::Message(message)] = &out[..] else { panic!("missing emission") };
            assert_eq!(message.topic, "negative");
            signs.push(message.value::<bool>().unwrap());
            digests.push(owner.emitted_digest());
        }
        println!("sign {bits} {} {} {} {} {}", sim.tick().0, signs[0], signs[1], digests[0], digests[1]);
    }
    std::panic::set_hook(Box::new(|_| {}));
    for malformed in [false, true] {
        let mut sim = Sim::new::<Uneven>(Lopsided(false), 1, Identity::default()).unwrap();
        let held = sim.save();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
            || sim.set_args(Lopsided(malformed))));
        let refused = result.is_err();
        if let Err(e) = result {
            let text = e.downcast_ref::<String>().unwrap();
            assert!(text.contains("`Args::decode` refuses (") && text.contains("a bool"));
        }
        println!("bool {} {refused} {} {}", data::encode(&Lopsided(malformed))[0],
                 sim.save() == held, sim.tick().0);
    }
}
