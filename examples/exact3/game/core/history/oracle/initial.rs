
fn hex(bytes: &[u8]) -> String {
    format!("x{}", bytes.iter().map(|b| format!("{b:02x}")).collect::<String>())
}

struct Route;
const OLD: Identity = Identity { logic: 7, content: 3 };
const BUILD: Identity = Identity { logic: 9, content: 11 };
impl Game for Route {
    type Args = ();
    fn registration() -> Registration {
        Registration::new().continues(BUILD, OLD, vec![])
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

pub fn record_initial() {
    for n in [0u32, 1, 17, 63] {
        let mut sim = Sim::new::<Computed>(n, 7, Identity::default()).unwrap();
        sim.set_args(100u32);
        sim.step(1);
        let saved = sim.save();
        let digest = Sim::inspect(&saved).unwrap().content[0].1;
        let loaded = Sim::load::<Computed>(&saved).unwrap();
        let open = sim.checkpoint().open();
        let Err(Refused::Content(fragment)) = edit(&mut sim, Blob::ID, 0, 1) else { panic!("computed edit") };
        assert_eq!(saved, sim.save());
        println!("make {} {n} {digest} {} {} {}", Blob::ID,
                 loaded.world().resource::<Blob>().0.len(), open.world().resource::<Blob>().0.len(),
                 fragment.data.code[1..].parse::<u32>().unwrap());
    }
    for saved in [OLD, BUILD, Identity::default()] {
        let sim = Sim::new::<Route>((), 7, saved).unwrap();
        let wire = sim.save();
        let accepted = sim.accepts_identity(saved, BUILD);
        for report in [false, true] {
            let loaded = if report {
                Sim::load_reported::<Route>(&wire).unwrap().0
            } else {
                Sim::load::<Route>(&wire).unwrap()
            };
            let id = Sim::identity_of(&loaded.save()).unwrap();
            println!("route {} {report} {accepted} {} {}", hex(&wire[..28]), id.logic, id.content);
        }
    }
    for n in [1, 4, 17] {
        let (source, a, b) = source(n);
        let mut sim = start::<0>(&source, a);
        edit(&mut sim, Blob::ID, b, 0).unwrap();
        let before = value(&sim);
        sim.step(1);
        let seen = sim.world().resource::<Seen>().0;
        println!("admit {} {a} {b} {before} {} {seen} {} {}", Blob::ID, value(&sim),
                 hex(&encode(&Blob(vec![17; n]))), hex(&encode(&Blob(vec![29; n]))));
    }
}

pub fn record_retained() {
    fn pair(sim: &Sim) -> String {
        format!("{} {}", value(sim), sim.world().resource::<Seen>().0)
    }
    for n in [1, 4, 17] {
        let (source, a, b) = source(n);
        let mut sim = start::<0>(&source, a);
        sim.hold_confirmation();
        let before = sim.checkpoint();
        edit(&mut sim, Blob::ID, b, 0).unwrap();
        let pending = sim.checkpoint();
        sim.step(1);
        let admitted = pair(&sim);
        let mut fork = pending.open();
        let opened = pair(&fork);
        sim.restore(&before).unwrap();
        sim.step(1);
        let cleared = pair(&sim);
        sim.restore(&pending).unwrap();
        sim.restore(&pending).unwrap();
        let restored = pair(&sim);
        sim.step(1);
        fork.step(1);
        assert_eq!(sim.save(), fork.save());
        println!("retain {} {} {a} {b} {admitted} {opened} {cleared} {restored} {} {} {} {}",
                 Blob::ID, Seen::ID, pair(&sim), pair(&fork),
                 hex(&encode(&Blob(vec![17; n]))), hex(&encode(&Blob(vec![29; n]))));
    }
}

pub fn record_session() {
    for n in [1, 4, 17] {
        let (source, a, b) = source(n);
        let mut sim = start::<0>(&source, a);
        edit(&mut sim, Blob::ID, a, 3).unwrap();
        edit(&mut sim, Blob::ID, b, 1).unwrap();
        let save = sim.save();
        let mut fork = sim.checkpoint().open();
        let mut values = Vec::new();
        for _ in 0..4 {
            fork.step(1);
            sim.step(1);
            assert_eq!(fork.save(), sim.save());
            values.push(value(&sim));
        }
        println!("session {} {a} {b} {} {} {} {} {} {} {}", Blob::ID,
                 hex(&save), hex(&encode(&Blob(vec![17; n]))), hex(&encode(&Blob(vec![29; n]))),
                 values[0], values[1], values[2], values[3]);
    }
}

pub fn record_metadata() {
    use exact_game_core::authoring::{Asset, Description, Node, Role, Tool, FORMAT};
    let mut w = exact_game_core::data::Writer::new();
    Identity::shape().encode(&mut w);
    let shape = w.into_bytes();
    for (hz, chance, code) in [(60, 7, false), (120, u64::MAX, true)] {
        let d = Description {
            format: FORMAT, hz, chance,
            lists: vec![], columns: vec![],
            tools: vec![Tool { role: Role::Args, node: 1, path: "Args".into() }],
            nodes: vec![Node::Leaf(4), Node::Option(0)],
            assets: vec![Asset { name: "flag".into(), kind: 2, code, path: "p".into(),
                                facts: vec!["x".into()], file: "s".into(), line: 42 }],
        };
        println!("metadata {hz} {chance} {code} {} {}", hex(&shape), hex(&d.export()));
    }
}
