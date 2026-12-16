mod games;
mod blob_cases;

fn hex(bytes: &[u8]) -> String {
    format!("x{}", bytes.iter().map(|b| format!("{b:02x}")).collect::<String>())
}

fn bell_cases() {
    use exact_game_drift::{CROSSED, Wind};
    for (tap, down, up, ring) in [(4,6,9,false), (0,0,1,true), (5,3,3,false), (11,1,11,true)] {
        let mut sim = games::bell(&[]).unwrap();
        let event = |at, kind| InputEvent { at: Tick(at), player: Player(0), kind };
        sim.input(event(tap, InputKind::Pressed("tap".into()))).unwrap();
        sim.input(event(tap, InputKind::Released("tap".into()))).unwrap();
        sim.input(event(down, InputKind::Pressed("hold".into()))).unwrap();
        sim.input(event(up, InputKind::Released("hold".into()))).unwrap();
        if ring { games::ring(&mut sim, tap, 0).unwrap(); }
        sim.step(12);
        let mut messages = vec![];
        let mut cues = vec![];
        let digest = sim.emitted_digest();
        for row in sim.deliver(&mut Delivery::new(sim.lifetime()), Policy::Live).unwrap() {
            match row {
                Outbound::Message(m) => messages.extend(data::encode(&m)),
                Outbound::Cue(c) => cues.extend(data::encode(&c)),
                _ => unreachable!(),
            }
        }
        let gusts = sim.world().resource::<Wind>().gusts;
        let Err(Refused::InputBeforeNow { at, now }) =
            sim.input(event(3, InputKind::Pressed("tap".into()))) else { panic!("late press admitted") };
        println!("bell {tap} {down} {up} {ring} {} {gusts} {digest} {} {} {} {}",
                 CROSSED.id, at.0, now.0, hex(&messages), hex(&cues));
    }
}
