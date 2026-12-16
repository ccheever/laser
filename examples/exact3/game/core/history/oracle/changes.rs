
// Included beside the real Signed and Keeper fixtures from tests/edges.rs.
use std::cell::Cell;

fn changes() {
    for bits in [0x80000000u32, 1, 0xffc00001, 0xff800000, 0x7f800000, 0, 0xbf800000] {
        let mut sim = Sim::new::<Signed>(1.0, 1, Identity::default()).unwrap();
        let held = sim.save();
        let event = |at, bytes| InputEvent {
            at: Tick(at), player: Player(0), kind: InputKind::Arguments(bytes)
        };
        let refused = sim.input(event(1, vec![7])).unwrap_err();
        assert!(refused.to_string().contains("does not decode"));
        assert_eq!(held, sim.save());
        for (at, raw) in [(3, 0xbf800000), (1, 0x80000000), (1, bits)] {
            sim.input(event(at, data::encode(&f32::from_bits(raw)))).unwrap();
        }
        let bytes = sim.save();
        let mut twin = Sim::load::<Signed>(&bytes).unwrap();
        assert_eq!(twin.save(), bytes);
        let mut masks = vec![];
        for owner in [&mut sim, &mut twin] {
            owner.step(4);
            let mut cursor = Delivery::new(owner.lifetime());
            let sent = owner.deliver(&mut cursor, Policy::Live).unwrap();
            let mut mask = 0u32;
            assert_eq!(sent.len(), 4);
            for item in sent {
                let Outbound::Message(message) = item else { panic!("expected Signed message"); };
                mask = mask * 2 + u32::from(message.value::<bool>().unwrap());
            }
            masks.push(mask);
        }
        assert_eq!(sim.save(), twin.save());
        print!("changes {bits} {} {} ", masks[0], masks[1]);
        for byte in bytes { print!("{byte:02x}"); }
        println!();
    }
    use kept::{Keeper, Ledger};
    for (a, b) in [(2, 3), (0, u32::MAX), (u32::MAX, 1)] {
        let mut sim = Sim::new::<Keeper>((), 1, Identity::default()).unwrap();
        sim.hold_confirmation();
        let cp = sim.checkpoint();
        let mut open = cp.open();
        let read = |s: &Sim| s.world().resource::<Ledger>().entries[0];
        sim.edit(|w| w.resource_mut::<Ledger>().entries[0] = a);
        let forked = read(&open);
        open.edit(|w| w.resource_mut::<Ledger>().entries[0] = b);
        let live = read(&sim);
        sim.restore(&cp).unwrap();
        let first = read(&sim);
        sim.restore(&cp).unwrap();
        println!("resource {a} {b} {forked} {live} {first} {} {} {}", read(&sim), read(&open), read(&cp.open()));
    }
}
