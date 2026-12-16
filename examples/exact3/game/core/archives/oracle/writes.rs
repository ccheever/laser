// A scenario whose every put and drop is logged. oracle/writes.py links it
// once against the unmodified crate and once against the K-backed copy,
// requires the two logs to be equal, and keeps the K writes the second run
// recorded whose results are bytes the store received.
use exact_game_core::{
    components, AutosaveTracker, Component, Content, Data, Game, Identity, Input, PagedMap,
    PagedVec, Registration, Sim, World,
};
use exact_game_durable::{FaultStore, Refusal, Store};

#[derive(Clone, Copy, Debug, PartialEq, Data)]
#[data(name = "archives.writes.Pos")]
struct Pos {
    x: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Data)]
#[data(name = "archives.writes.Vel")]
struct Vel {
    v: i32,
}
#[derive(Clone, Copy, Debug, PartialEq, Data)]
#[data(name = "archives.writes.Weather")]
struct Weather {
    wind: i32,
}
#[derive(Clone, Copy, Debug, PartialEq, Data)]
#[data(name = "archives.writes.Calm")]
struct Calm {
    seed: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Data)]
#[data(name = "archives.writes.Unused")]
struct Unused {
    n: u8,
}
#[derive(Clone, Copy, Debug, PartialEq, Data)]
#[data(name = "archives.writes.Note")]
struct Note {
    text: [u8; 24],
}
#[derive(Clone, Copy, Debug, PartialEq, Data)]
#[data(name = "archives.writes.Fog")]
struct Fog {
    d: u16,
}
#[derive(Clone, Copy, Debug, PartialEq, Data)]
#[data(name = "archives.writes.Tide")]
struct Tide {
    t: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Data)]
#[data(name = "archives.writes.Moon")]
struct Moon {
    m: i64,
}
// Two columns and seven resources: one changes every tick, five never
// change and one is never inserted. With more resources than columns, an
// unchanged resource lies past the column count in id order.
components! { saved: [Pos, Vel], resources: [Weather, Calm, Unused, Note, Fog, Tide, Moon], }

struct W;
impl Game for W {
    type Args = u32;
    fn registration() -> Registration {
        Registration::new().list(list()).page_rows(64)
    }
    fn setup(w: &mut World, n: &u32) {
        for i in 0..*n {
            let e = w.spawn(Pos { x: i as f32 });
            if i % 3 == 0 {
                w.insert(e, Vel { v: i as i32 });
            }
        }
        w.insert_resource(Weather { wind: 1 });
        w.insert_resource(Calm { seed: 9 });
        w.insert_resource(Note { text: [7; 24] });
        w.insert_resource(Fog { d: 3 });
        w.insert_resource(Tide { t: 11 });
        w.insert_resource(Moon { m: -5 });
    }
    // Each tick rewrites a different set of pages and despawns a few rows.
    fn tick(w: &mut World, _: &Input, _: &u32) {
        let t = w.tick().0;
        for (e, mut p) in w.query::<&mut Pos>().iter() {
            if (u64::from(e.index) / 64) % 5 == t % 5 {
                p.x += 1.0;
            }
        }
        for (e, mut v) in w.query::<&mut Vel>().iter() {
            if u64::from(e.index) / 64 == t % 7 {
                v.v -= 1;
            }
        }
        let doomed: Vec<_> = w
            .query::<&Pos>()
            .iter()
            .filter(|(e, _)| u64::from(e.index) % 97 == t % 97)
            .map(|(e, _)| e)
            .collect();
        for e in doomed {
            w.despawn(e);
        }
        w.resource_mut::<Weather>().wind += 1;
    }
}

fn digest(b: &[u8]) -> u64 {
    b.iter().fold(0xcbf29ce484222325u64, |h, x| {
        (h ^ u64::from(*x)).wrapping_mul(0x100000001b3)
    })
}

#[derive(Default)]
struct Logged {
    inner: FaultStore,
    log: Vec<String>,
}
impl Store for Logged {
    fn put(&mut self, k: &str, b: &[u8]) -> Result<(), Refusal> {
        self.log.push(format!("put {k} {} {:016x}", b.len(), digest(b)));
        self.inner.put(k, b)
    }
    fn get(&self, k: &str) -> Result<Option<Vec<u8>>, Refusal> {
        self.inner.get(k)
    }
    fn drop(&mut self, k: &str) -> Result<(), Refusal> {
        self.log.push(format!("drop {k}"));
        self.inner.drop(k)
    }
    fn names(&self) -> Result<Vec<String>, Refusal> {
        self.inner.names()
    }
}

fn main() {
    // 2200 rows: 35 pages a table, and args whose first byte 0x98 is not UTF-8.
    let id = Identity {
        logic: 0x77,
        content: 2,
    };
    let mut sim = Sim::new::<W>(2200, 5, id).unwrap();
    let mut s = Logged::default();
    let mut t = AutosaveTracker::new("w").unwrap();
    for i in 0..8 {
        let d = t.capture_delta(&sim);
        println!("{i} {:?}", t.commit(&mut s, d));
        // The commit after the fourth sees no change, and the reopened
        // tracker adopts the sim as the last commit left it.
        if i != 3 && i != 7 {
            sim.step(1);
        }
    }
    // A reopened tracker writes against the root it loaded.
    let mut t = AutosaveTracker::open("w", &s).unwrap();
    println!("adopted {}", t.adopt_loaded_sim(&sim));
    for i in 0..3 {
        sim.step(1);
        let d = t.capture_delta(&sim);
        println!("r{i} {:?}", t.commit(&mut s, d));
    }
    // Supplied content: the save carries content args and a digest resource.
    use content_and_paged_game::{Palette, G};
    let content = Content::default();
    let palette = content.add(exact_game_core::data::encode(&Palette {
        entries: [1, 2, 3, 4, 5, 6, 7, 8],
    }));
    let mut sim = Sim::new_with::<G>(
        300,
        9,
        Identity {
            logic: 7,
            content: 3,
        },
        &content,
        &[(Palette::ID, palette)],
    )
    .unwrap();
    let mut t = AutosaveTracker::new("c").unwrap();
    for i in 0..3 {
        let d = t.capture_delta(&sim);
        println!("c{i} {:?}", t.commit(&mut s, d));
        sim.step(1);
    }
    for l in &s.log {
        println!("{l}");
    }
}
