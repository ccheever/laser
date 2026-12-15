use super::*;
use fixtures::{Extra, Gauge};

struct Bound(engine::EngineKey, u32);
struct Loose(engine::EngineKey);
impl engine::DerivedCapability for Bound {
    const NAME: &'static str = "z";
    fn invalidate(&mut self) {
        self.1 += 1;
    }
}
impl engine::DerivedCapability for Loose {
    const NAME: &'static str = "a";
    fn invalidate(&mut self) {}
}
struct WorldGame;
impl Game for WorldGame {
    type Args = ();
    fn registration() -> Registration {
        Registration::new()
            .capability(Some(fixtures::list()), |k| Box::new(Bound(k, 0)))
            .capability(None, |k| Box::new(Loose(k)))
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

pub fn harvest() {
    let mut sim = Sim::new::<WorldGame>((), 1, Identity::default()).unwrap();
    sim.edit(|w| {
        let key = w.capability::<Bound>().0;
        let loose = w.capability::<Loose>().0;
        let e = w.spawn(());
        for (bound, k) in [(true, key), (false, loose)] {
            for op in 0..3 {
                let allowed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match op {
                    0 => engine::insert(w, &k, e, Gauge(7)),
                    1 => {
                        engine::remove::<Gauge>(w, &k, e);
                    }
                    _ => {
                        drop(engine::get_mut::<Gauge>(w, &k, e));
                    }
                }))
                .is_ok();
                println!(
                    "write {op} {bound} {} {} {allowed}",
                    Gauge::LIST.0,
                    Gauge::LIST.0
                );
            }
        }
        let wrong = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            engine::insert(w, &key, e, Transform::default());
        }))
        .is_ok();
        println!(
            "write 0 true {} {} {wrong}",
            Gauge::LIST.0,
            Transform::LIST.0
        );
        for value in [None, Some(0), Some(17)] {
            let mut raw = vec![value.is_some() as u8];
            if let Some(b) = value {
                w.insert_resource(Extra(b));
                raw.push(b);
            }
            println!(
                "digest {} {}",
                hex(&raw),
                engine::resource_digest::<Extra>(w, &key)
            );
        }
        let since = engine::marks(w, &key).revision();
        let other = w.spawn(Gauge(1));
        w.insert(e, Gauge(0));
        w.remove::<Gauge>(other);
        let gone = w.spawn(Gauge(2));
        w.despawn(gone);
        let m = engine::marks(w, &key);
        for i in m.marked::<Gauge>(since) {
            let entity = m.entity(i);
            let present = entity.is_some_and(|e| w.has::<Gauge>(e));
            let changed = m.changed::<Gauge>(since).any(|e| e.index == i);
            println!("changed {present} {} {changed}", entity.is_some());
        }
        let b = w.capability_mut::<Bound>();
        let checkpoint = b.checkpoint();
        let Cost::Bytes(bytes) = b.checkpoint_cost() else {
            panic!()
        };
        println!("effect 0 {} {bytes}", b.1);
        b.restore(&*checkpoint);
        println!("effect 1 {} {bytes}", b.1);
        b.1 = 0;
        let mut writer = data::Writer::new();
        b.save(&mut writer);
        println!("effect 2 {} {}", b.1, writer.as_bytes().len());
        b.load(&mut data::Reader::new(&[])).unwrap();
        println!("effect 3 {} {bytes}", b.1);
    });
    let wire = WireLists::lists(Drift::registration().lists());
    let live = Sim::new::<Drift>(Default::default(), 0, Identity::default()).unwrap();
    let mut seed = 0x5ca1ab1eu64;
    let mut keys = vec![0, u64::MAX];
    for _ in 0..8 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        keys.push(seed);
    }
    keys.extend(wire.words.chunks_exact(4).map(|p| p[1]));
    let values: Vec<_> = keys
        .iter()
        .map(|&id| {
            live.registered_name(id)
                .map_or("-".into(), |s| hex(s.as_bytes()))
        })
        .collect();
    println!(
        "lookup {} {} {} {}",
        words(&wire.words),
        hex(&wire.text),
        words(&keys),
        values.join(",")
    );
}

struct Unowned;
impl Game for Unowned {
    type Args = ();
    fn registration() -> Registration {
        Registration::new()
            .list(fixtures::list())
            .capability(None, |k| Box::new(Loose(k)))
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

fn denied<C: exact_game_core::Stored>(
    w: &mut World,
    key: engine::EngineKey,
    e: Entity,
    owner: u32,
    cap: &str,
) {
    let payload = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        drop(engine::get_mut::<C>(w, &key, e));
    }))
    .unwrap_err();
    let message = payload.downcast_ref::<String>().unwrap();
    println!(
        "deny {owner} {} {} {}",
        hex(std::any::type_name::<C>().as_bytes()),
        hex(cap.as_bytes()),
        hex(message.as_bytes())
    );
}

pub fn marks() {
    let mut game = Sim::new::<WorldGame>((), 1, Identity::default()).unwrap();
    game.edit(|w| {
        let loose = w.capability::<Loose>().0;
        let key = w.capability::<Bound>().0;
        let e = w.spawn(());
        denied::<Transform>(w, loose, e, 0, "");
        denied::<Gauge>(w, loose, e, 1, "z");
        let entities: Vec<_> = (0..1030).map(|_| w.spawn(())).collect();
        let since = engine::marks(w, &key).revision();
        for i in [
            0, 2, 4, 8, 10, 20, 30, 40, 50, 51, 60, 61, 62, 63, 64, 511, 512, 1025,
        ] {
            w.insert(entities[i], Gauge(i as u32));
        }
        w.despawn(entities[2]);
        w.remove::<Gauge>(entities[4]);
        w.insert_resource(Extra(42));
        let m = engine::marks(w, &key);
        let ids = m.marked::<Gauge>(since).collect::<Vec<_>>();
        let mut pages = Vec::new();
        for (page, run) in m.changed_pages::<Gauge>(since) {
            pages.extend([page as u64, run.start as u64, run.end as u64]);
        }
        let rows = m.pages::<Gauge>().rows();
        println!(
            "pages {rows} {} {}",
            words(&ids.iter().map(|&i| i as u64).collect::<Vec<_>>()),
            words(&pages)
        );
        let mut activity = Vec::new();
        for i in ids {
            let item = m.entity(i);
            activity.extend([i as u64, item.map_or(u64::MAX, |e| e.generation as u64)]);
        }
        print!("activity {}", words(&activity));
    });
    let wake = game.why_awake();
    for id in [Gauge::ID, Extra::ID] {
        let name = game.registered_name(id).unwrap();
        let m = wake.marked.iter().find(|m| m.name == name).unwrap();
        let items: Vec<_> = m
            .entities
            .iter()
            .map(|e| (e.generation as u64) << 32 | e.index as u64)
            .collect();
        print!(" {} {}", m.rows, words(&items));
    }
    println!();
    let mut free = Sim::new::<Unowned>((), 1, Identity::default()).unwrap();
    free.edit(|w| {
        let loose = w.capability::<Loose>().0;
        let e = w.spawn(());
        denied::<Gauge>(w, loose, e, 2, "");
    });
}
