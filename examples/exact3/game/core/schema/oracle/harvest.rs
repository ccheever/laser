include!(concat!(
    env!("RUST_TREE"),
    "/game/core/tests/description.rs"
));

struct Policy<const HZ: u32, const ROWS: usize>;
impl<const HZ: u32, const ROWS: usize> Game for Policy<HZ, ROWS> {
    type Args = ();
    fn registration() -> Registration {
        Registration::new().hz(HZ).page_rows(ROWS)
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

fn policy<const HZ: u32, const ROWS: usize>() {
    let code = match Sim::new::<Policy<HZ, ROWS>>((), 0, Identity::default()) {
        Ok(_) => 0,
        Err(SimError::Shape {
            what: "a tick rate is at least one tick a second",
        }) => 1,
        Err(SimError::Shape {
            what: "a page holds 64 or 512 rows",
        }) => 2,
        _ => panic!("unexpected admission"),
    };
    println!("policy {HZ} {ROWS} {code}");
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("marks") {
        return engine_vectors::marks();
    }
    layout::<0>();
    layout::<1>();
    layout::<2>();
    layout::<3>();
    layout::<4>();
    layout::<5>();
    engine_vectors::harvest();
    let d = Sim::describe::<Unconstructible>();
    policy::<0, 0>();
    policy::<0, 64>();
    policy::<1, 63>();
    policy::<1, 64>();
    policy::<1, 65>();
    policy::<60, 511>();
    policy::<60, 512>();
    policy::<60, 513>();
    policy::<60, 4294967360>();
    policy::<{ u32::MAX }, 64>();
    println!("hz {}", d.tick_rate);
    describe::<Unconstructible>();
    describe::<fixtures::Scene<0>>();
    admission::<0>();
    admission::<1>();
    admission::<2>();
    admission::<3>();
    admission::<4>();
    admission::<5>();
    admission::<6>();
    admission::<7>();
    admission::<8>();
    admission::<9>();
    admission::<10>();
}

include!("adapter/transport.rs");

fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "-".into();
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn words(v: &[u64]) -> String {
    if v.is_empty() {
        return "-".into();
    }
    v.iter().map(u64::to_string).collect::<Vec<_>>().join(",")
}

fn describe<G: Game>() {
    let reg = G::registration();
    let w = WireLists::lists(reg.lists());
    let d = Sim::describe::<G>();
    let ids = |rows: &[(u64, data::Shape)]| words(&rows.iter().map(|p| p.0).collect::<Vec<_>>());
    let mut args = data::Writer::new();
    d.arguments.encode(&mut args);
    let mut inputs = data::Writer::new();
    d.input_shapes.encode(&mut inputs);
    let mut game_args = data::Writer::new();
    G::Args::shape().encode(&mut game_args);
    let mut event = data::Writer::new();
    InputEvent::shape().encode(&mut event);
    println!(
        "describe {} {} {} {} {} {} {} {} {} {}",
        words(&w.words),
        hex(&w.text),
        ids(&d.columns),
        ids(&d.resources),
        d.tick_rate,
        d.chance,
        hex(game_args.as_bytes()),
        hex(event.as_bytes()),
        hex(args.as_bytes()),
        hex(inputs.as_bytes())
    );
}

mod fixtures {
    use super::*;
    #[derive(Clone, Copy, Data)]
    pub struct Gauge(pub u32);
    #[derive(Clone, Copy, Data)]
    pub struct Extra(pub u8);
    #[derive(Clone, Copy)]
    pub struct Cache;
    impl Rebuild for Cache {
        const READS: &'static [u64] = &[Gauge::ID];
        fn rebuild(_: &mut World, _: Cleared<'_>) {}
    }
    components! {saved:[Gauge], derived:[Cache], resources:[Extra]}
    impl PagedResource for Extra {
        fn paged_hash(&self, _: bool) -> u64 {
            self.0 as u64
        }
        fn paged_difference(&self, _: &Self) -> Option<PagedDifference> {
            None
        }
    }
    pub struct Sensor;
    impl engine::DerivedCapability for Sensor {
        const NAME: &'static str = "μ";
        fn invalidate(&mut self) {}
    }
    pub struct Scene<const N: u32>;
    impl<const N: u32> Game for Scene<N> {
        type Args = ();
        fn setup(_: &mut World, _: &()) {}
        fn tick(_: &mut World, _: &Input, _: &()) {}
        fn registration() -> Registration {
            let r = Registration::new();
            let l = list();
            match N {
                1 => r.list(l).list(l),
                2..=4 => {
                    let c = &l.columns[1];
                    let bad = ColumnEntry {
                        id: if N == 2 { Gauge::ID } else { 0 },
                        name: "a",
                        short: c.short,
                        writer: c.writer,
                        about: c.about,
                        class: c.class,
                        kind: c.kind,
                        reads: if N == 3 { &[] } else { &[u64::MAX] },
                        rebuild: c.rebuild,
                    };
                    let cols = Box::leak(vec![bad].into_boxed_slice());
                    let other = Box::leak(Box::new(List {
                        id: ListId(1234),
                        columns: cols,
                        resources: &[],
                        looks: &[],
                        cues: &[],
                        name: "test",
                        path: "test",
                        deadlines: None,
                    }));
                    r.list(l).list(other)
                }
                5 => r
                    .capability(None, |_| Box::new(Sensor))
                    .capability(None, |_| Box::new(Sensor)),
                6 => r.supplied::<Extra>(|_, _| panic!()),
                7 => r
                    .list(l)
                    .supplied::<Extra>(|_, _| panic!())
                    .supplied::<Extra>(|_, _| panic!()),
                8 => r.paged::<Extra>(),
                9 => r.list(l).paged::<Extra>().paged::<Extra>(),
                10 => r
                    .list(l)
                    .paged::<Extra>()
                    .supplied::<Extra>(|_, _| panic!()),
                _ => r.list(l),
            }
        }
    }
}

fn admission<const N: u32>() {
    use fixtures::*;
    let reg = Scene::<N>::registration();
    let mut w = WireLists::lists(reg.lists());
    for id in reg.supplied_ids() {
        w.push(12, id, "");
    }
    if N == 5 {
        for _ in 0..2 {
            w.push(8, 0, "μ");
        }
    }
    if N >= 8 {
        w.push(11, Extra::ID, "");
    }
    if N == 9 {
        w.push(11, Extra::ID, "");
    }
    let (code, x, y) = match Sim::new::<Scene<N>>((), 1, Identity::default()) {
        Ok(_) => (0, "-".into(), "-".into()),
        Err(SimError::DuplicateList { name }) => (3, hex(name.as_bytes()), "-".into()),
        Err(SimError::DuplicateId { name, other }) => {
            (4, hex(name.as_bytes()), hex(other.as_bytes()))
        }
        Err(SimError::DerivedReadsNothing { name }) => (5, hex(name.as_bytes()), "-".into()),
        Err(SimError::DerivedReadsUnknown { name, id }) => {
            (6, hex(name.as_bytes()), id.to_string())
        }
        Err(SimError::DuplicateCapability { first, second, .. }) => {
            (7, first.to_string(), second.to_string())
        }
        Err(SimError::Content { id, why }) => (
            if why == "is not registered" {
                8
            } else {
                assert_eq!(why, "is declared twice");
                9
            },
            id.to_string(),
            "-".into(),
        ),
        Err(SimError::Shape { what }) if what.starts_with("paged resource") => {
            (10, "-".into(), "-".into())
        }
        Err(e) => panic!("{e}"),
    };
    println!(
        "admit {} {} {} {code} {x} {y}",
        words(&w.words),
        hex(&w.text),
        if N == 5 { 2 } else { 0 }
    );
}

#[path = "engine.rs"]
mod engine_vectors;

#[derive(Default, Clone)]
struct Pair<const MODE: u32>;
impl<const M: u32> Data for Pair<M> {
    fn encode(&self, w: &mut data::Writer) {
        w.bool(false);
        w.bool(false);
    }
    fn decode(r: &mut data::Reader) -> Result<Self, data::DecodeError> {
        r.bool()?;
        r.bool()?;
        Ok(Self)
    }
    fn shape() -> data::Shape {
        use data::{Field, Record, Shape};
        let id = match M {
            2 | 3 => data::fnv1a(b"exact.paged.map"),
            4 | 5 => data::fnv1a(b"exact.paged.entry"),
            _ => 7,
        };
        let row = |id, name, fields| {
            Shape::Record(Record {
                id,
                name,
                fields,
                retired: Default::default(),
            })
        };
        let field = |tag, shape| Field {
            tag,
            name: "n",
            shape,
            default: None,
        };
        let a = row(id, "left", vec![field(0, Shape::Bool)]);
        let b = row(
            id,
            "right",
            vec![field(0, if M == 0 { Shape::Bool } else { Shape::U32 })],
        );
        row(
            123,
            "pair",
            vec![
                field(0, Shape::Option(Box::new(a))),
                field(1, Shape::Option(Box::new(b))),
            ],
        )
    }
}
impl<const M: u32> Game for Pair<M> {
    type Args = Self;
    fn registration() -> Registration {
        let reg = Registration::new();
        if M == 3 || M == 5 {
            reg.seed_one_map_identity()
        } else {
            reg
        }
    }
    fn setup(_: &mut World, _: &Self) {}
    fn tick(_: &mut World, _: &Input, _: &Self) {}
}
fn layout<const M: u32>() {
    let code = match Sim::new::<Pair<M>>(Pair, 0, Identity::default()) {
        Ok(_) => 0,
        Err(SimError::DuplicateId {
            name: "right",
            other: "left",
        }) => 4,
        Err(e) => panic!("{e}"),
    };
    let mut w = data::Writer::new();
    Pair::<M>::shape().encode(&mut w);
    println!("layout {} {} {code}", hex(w.as_bytes()), M == 3 || M == 5);
}
