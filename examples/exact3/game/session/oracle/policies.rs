use exact_game_core::{InputEvent, InputKind, Insets, Player, PointerPhase};
use exact_game_session::{supported_encodings, Seed, Session, BOUND};
use exact_gpu_device::{Capabilities, Format};
use std::io::Write;
type Refusal = u32;
mod refusal {
    pub fn registration(_: &str) -> u32 {
        1
    }
    pub fn stale_generation() -> u32 {
        2
    }
    pub fn load_error(e: exact_game_core::LoadError) -> exact_game_core::LoadError {
        e
    }
    pub fn load_failed(_: exact_game_core::LoadError) -> u32 {
        3
    }
}
fn supplied(b: &[u8]) -> Result<(exact_game_core::Content, (), ()), u32> {
    let _ = b;
    Ok((Default::default(), (), ()))
}
struct ViewIndex {
    dirty: Vec<usize>,
    dirty_at: Vec<Option<usize>>,
    dirty_visits: usize,
}
struct ShaderHost(u32);
type ShaderKeys = u32;
type PreparedKeys = u32;
impl ShaderHost {
    fn shader_origin(&self, source: &str) -> Option<(&'static str, usize)> {
        assert_eq!(source, "source");
        Some(("row", 37))
    }
    fn prepare_shader_keys(&self, keys: u32) -> Result<u32, String> {
        assert_eq!(keys, 27);
        Ok(31)
    }
    fn commit_shader_keys(&mut self, prepared: u32) {
        self.0 = prepared;
    }
}
fn key_rows(w: &mut impl Write) {
    use std::panic::{catch_unwind, AssertUnwindSafe};
    for made in [false, true] {
        for recording in [false, true] {
            for op in 0..4 {
                let mut k = Keys {
                    renderer: made.then_some(ShaderHost(0)),
                    record_selections: recording,
                };
                let (tag, error) = match op {
                    0 => match k.shader_origin("source") {
                        None => (0, String::new()),
                        Some(("row", 37)) => (1, String::new()),
                        _ => unreachable!(),
                    },
                    1 => match k.record_shader_selections() {
                        Ok(()) => (2, String::new()),
                        Err(e) => (5, e),
                    },
                    2 => match k.prepare_shader_keys(27) {
                        Ok(31) => (3, String::new()),
                        Err(e) => (6, e),
                        _ => unreachable!(),
                    },
                    _ => match catch_unwind(AssertUnwindSafe(|| k.commit_shader_keys(31))) {
                        Ok(()) => {
                            assert_eq!(k.renderer.unwrap().0, 31);
                            (4, String::new())
                        }
                        Err(e) => (7, e.downcast_ref::<String>().unwrap().clone()),
                    },
                };
                let value = tag + 256 * u32::from(k.record_selections);
                writeln!(
                    w,
                    "key_request {op} {made} {recording} {value} {}",
                    hex(error.as_bytes())
                )
                .unwrap();
            }
        }
    }
}
struct Keys {
    renderer: Option<ShaderHost>,
    record_selections: bool,
}
struct Gate {
    written: bool,
    bound: u32,
}
impl Gate {
    fn writing(&self) -> bool {
        self.written
    }
}
#[derive(Default)]
struct World {
    generation: u32,
    pending: Vec<u32>,
    seed: Option<Seed>,
    arriving: bool,
    arrive: Option<()>,
    taped: Option<()>,
    supplied: bool,
    paused: bool,
}
impl World {
    fn seeded(&self, s: Seed) -> bool {
        self.seed == Some(s)
    }
    fn sim_mut(&mut self) -> &mut Self {
        self
    }
    fn is_paused(&self) -> bool {
        self.paused
    }
}
struct Move {
    phase: PointerPhase,
}
struct Work;
impl Work {
    fn new_lifetime(&mut self) {}
}
struct History {
    history: Option<u32>,
    epoch: u64,
    reset: u64,
    work: Work,
    snapshot: bool,
}
struct Sim(u64);
impl Sim {
    fn lifetime(&self) -> &u32 {
        &3
    }
    fn looks(&self) -> &Self {
        self
    }
    fn reset_serial(&self) -> u64 {
        self.0
    }
}
struct Value(u64, &'static str);
impl Value {
    fn born(&self) -> u64 {
        self.0
    }
    fn bytes(&self) -> &[u8] {
        self.1.as_bytes()
    }
}
struct Rect {
    rect: [f32; 4],
    tint: [u8; 4],
    depth: f32,
}
include!("decisions.rs");
fn hex(b: &[u8]) -> String {
    format!(
        "x{}",
        b.iter().map(|x| format!("{x:02x}")).collect::<String>()
    )
}
pub fn record(w: &mut impl Write) {
    key_rows(w);
    colours::record(w);
    live::cases(w);
    attachment::cases(w);
    content::record(w);
    publication::cases(w);
    rebuild_trace::record(w);
    for (hz, cap) in [(0, 0), (0, 2), (1, 0), (1, 1), (u32::MAX, u64::MAX)] {
        let valid = std::panic::catch_unwind(|| exact_game_session::Clock::live(hz, cap)).is_ok();
        writeln!(w, "check clock_can_live {valid} {hz} {cap}").unwrap();
    }
    let mut s = Session::new(1, 1);
    for (i, &seed) in SEEDS.iter().enumerate() {
        s.seed = Some(seed);
        for j in [i, (i + 1) % SEEDS.len()] {
            writeln!(w, "check seeded {} {i} {j} true", s.seeded(SEEDS[j])).unwrap();
        }
    }
    s.seed = None;
    for &x in &[0., -0., 0.5, -0.5, f32::INFINITY, f32::NAN, f32::MAX] {
        for i in 0..4 {
            let mut v = [1.; 4];
            v[i] = x;
            let [top, right, bottom, left] = v;
            let ok = validate_safe_area(Insets {
                top,
                right,
                bottom,
                left,
            })
            .is_ok();
            writeln!(
                w,
                "check safe {ok} f:{} f:{} f:{} f:{}",
                top.to_bits(),
                right.to_bits(),
                bottom.to_bits(),
                left.to_bits()
            )
            .unwrap();
        }
    }
    for slots in [
        vec![],
        vec![0],
        vec![3],
        vec![1, 2],
        vec![2, 3],
        vec![3, 1, 0],
        vec![0, 2, 1, 3],
    ] {
        for at in 0..4 {
            let mut v = ViewIndex {
                dirty: slots.clone(),
                dirty_at: vec![None; 4],
                dirty_visits: 0,
            };
            for (i, &j) in slots.iter().enumerate() {
                v.dirty_at[j] = Some(i)
            }
            let pos = v.dirty_at[at].map_or(0, |x| x + 1);
            let end = v.dirty_at[3].map_or(0, |x| x + 1);
            let n = slots.len();
            let tail = *slots.last().unwrap_or(&0);
            v.remove_dirty(at, 3);
            let drop = if n != v.dirty.len() { pos } else { 0 };
            let fill = if drop > 0 && drop <= v.dirty.len() {
                drop
            } else {
                0
            };
            let moved = v.dirty.iter().position(|&x| x == at).map_or(0, |x| x + 1);
            writeln!(
                w,
                "dirty {at} 3 {pos} {end} {n} {tail} {drop} {fill} {moved} {}",
                v.dirty_visits
            )
            .unwrap();
        }
    }
    for b in [
        vec![],
        vec![9],
        vec![0, 0, 0, 0],
        vec![4, 5, 6, 2, 0, 0, 0],
        vec![9, 2, 0, 0, 0],
        vec![255; 8],
    ] {
        writeln!(
            w,
            "splitblob {} {}",
            hex(&b),
            split_supplied_blob(&b).map_or(1u64 << 32, |p| p.0.len() as u64)
        )
        .unwrap();
    }
    for c in [0, 32, 64, 96, 255, 128] {
        writeln!(
            w,
            "check encodings {} {c}",
            supported_encodings(Capabilities(c)).bits()
        )
        .unwrap();
    }
    for f in [
        Format::Rgba8Unorm,
        Format::Bgra8Unorm,
        Format::Rgba8UnormSrgb,
        Format::Depth32Float,
    ] {
        writeln!(w, "check supported {} {}", supported(f).is_ok(), f as u32).unwrap();
    }
    for a in [false, true] {
        let mut keys = Keys {
            renderer: a.then_some(ShaderHost(0)),
            record_selections: false,
        };
        writeln!(
            w,
            "check keys {} {a} true",
            keys.record_shader_selections().is_ok()
        )
        .unwrap();
        for n in [0, 17, u32::MAX] {
            writeln!(
                w,
                "check bound {} {n} {a}",
                bound(
                    Gate {
                        bound: n,
                        written: false
                    },
                    a
                )
            )
            .unwrap();
            let mut world = World {
                generation: 17,
                pending: vec![1],
                seed: a.then_some(Seed::RebuildCommitsFirst),
                ..Default::default()
            };
            writeln!(
                w,
                "check rebuild {} 17 {n} {a}",
                rebuild(&mut world, n).map_or(0, |early| if early { 2 } else { 1 })
            )
            .unwrap();
        }
        for b in [false, true] {
            let mut world = World {
                seed: b.then_some(Seed::RefusedMoveDropped),
                ..Default::default()
            };
            writeln!(
                w,
                "check retry {} {a} {b}",
                world.retry(if a { Err(()) } else { Ok(()) })
            )
            .unwrap();
            world.seed = b.then_some(Seed::CommitWhilePaused);
            world.paused = a;
            writeln!(w, "check commit {} {a} {b}", world.commit()).unwrap();
            let mut h = History {
                history: Some(if a { 1 } else { 3 }),
                epoch: u64::MAX,
                reset: 3,
                work: Work,
                snapshot: false,
            };
            let reset = 3 + b as u64;
            writeln!(
                w,
                "check history {} {} 3 {reset} {a}",
                h.history(&Sim(reset)),
                u64::MAX
            )
            .unwrap();
            for c in [false, true] {
                let gate = |written| Gate { written, bound: 0 };
                writeln!(w, "check open {} {a} {b} {c}", open(gate(a), gate(b), c)).unwrap();
                world.seed = c.then_some(Seed::RebuildLeavesGateOpen);
                world.arriving = a;
                world.arrive = b.then_some(());
                reopen(&mut world);
                writeln!(w, "check reopen {} {a} {b} {c}", world.arriving).unwrap();
                for seed in [
                    None,
                    Some(Seed::CoalesceOnlyTaped),
                    Some(Seed::FlushEveryContact),
                ] {
                    for supplied in [true, false] {
                        world.seed = seed;
                        world.supplied = supplied;
                        world.taped = c.then_some(());
                        let m = Move {
                            phase: if a {
                                PointerPhase::Move
                            } else {
                                PointerPhase::Down
                            },
                        };
                        writeln!(
                            w,
                            "check queue {} {a} {b} {c} {} {supplied} {}",
                            world.queue(m, b),
                            world.seeded(Seed::CoalesceOnlyTaped),
                            world.seeded(Seed::FlushEveryContact)
                        )
                        .unwrap();
                    }
                }
            }
        }
        for (birth, text) in [(5, "abc"), (7, "abc"), (5, "abd"), (5, "a")] {
            writeln!(
                w,
                "check changed {} {a} 5 {birth} b:abc b:{text}",
                changed(a, Value(5, "abc"), Value(birth, text))
            )
            .unwrap();
        }
    }
    for (player, name) in [
        (0, "jump"),
        (1, "jump"),
        (0, "jumps"),
        (0, "jumpx"),
        (0, "jamp"),
    ] {
        let mut e = super::sample(1, 1, 0, 0);
        let held = [(Player(player), name.to_string())];
        let cancel = reconcile(e.clone(), &held);
        e.kind = InputKind::Pressed("jump".into());
        let release = reconcile(e.clone(), &held);
        writeln!(w, "check kept {} 0 {player} b:jump b:{name}", release == 0).unwrap();
        writeln!(w, "check reconcile {release} 1 {}", release == 0).unwrap();
        e.kind = InputKind::Axis("jump".into(), [1.; 2]);
        writeln!(w, "check reconcile {} 2 false", reconcile(e, &held)).unwrap();
        writeln!(w, "check reconcile {cancel} 3 false").unwrap();
    }
    for points in [[-1., 1.], [8193., 1.]] {
        let e = s.pixels(points, 1.).unwrap_err();
        let (code, sentence) = (hex(e.code().as_bytes()), hex(e.to_string().as_bytes()));
        writeln!(
            w,
            "refusal {code} {sentence} {}",
            hex(String::from(e).as_bytes())
        )
        .unwrap();
    }
    for rows in [
        vec![([-1., 0.5, 2.5, 4.], 1., 3)],
        vec![
            ([0., 0., 4., 3.], 1., 5),
            ([0.51, 0.5, 3.6, 2.5], 1., 7),
            ([1., 0., 4., 3.], 0.9, 8),
        ],
        vec![([3., 3., 0., 0.], 0., 9), ([1., 1., 2., 2.], -1., 9)],
        vec![([0., 0., 1., 1.], 0., 0x12345678)],
    ] {
        let mut plane = vec![([0; 4], 0.); 12];
        write!(w, "paint").unwrap();
        for (rect, depth, tint) in rows {
            let p = Rect {
                rect,
                depth,
                tint: u32::to_le_bytes(tint),
            };
            let length = paint(4, 3, &p, &mut plane);
            for v in rect {
                write!(w, " {}", v.to_bits()).unwrap();
            }
            write!(w, " {} {tint} {}", depth.to_bits(), length.to_bits()).unwrap();
        }
        for (rgba, depth) in plane {
            write!(
                w,
                " {}",
                u32::from_le_bytes(rgba) as u64 | ((depth.to_bits() as u64) << 32)
            )
            .unwrap();
        }
        writeln!(w).unwrap();
    }
    for (x, limit) in [
        (f32::NAN, 4u32),
        (f32::NEG_INFINITY, 4),
        (0.5, 4),
        (f32::from_bits(0.5f32.to_bits() + 1), 0),
        (f32::from_bits(0.5f32.to_bits() + 1), 4),
        (16_777_216.0, 16_777_217),
        (16_777_218.0, 16_777_217),
        (16_777_218.0, 16_777_216),
        (16_777_218.0, 16_777_218),
        (16_777_220.0, 16_777_219),
        (f32::MAX, 4_294_967_167),
        (f32::MAX, 4_294_967_168),
        (4_294_967_296.0, 4_294_967_168),
        (4_294_967_296.0, u32::MAX),
        (f32::INFINITY, u32::MAX),
    ] {
        let out = (x - 0.5).ceil().max(0.).min(limit as f32) as u32;
        writeln!(w, "edge {} {limit} {out}", x.to_bits()).unwrap();
    }
}
mod rebuild_trace {
    use super::{refusal, Format, Refusal, Seed};
    use std::{cell::RefCell, io::Write, rc::Rc};
    type Trace = Rc<RefCell<Vec<u32>>>;
    struct Renderer(Trace, bool);
    impl Renderer {
        fn rebuild(&mut self, g: u32) {
            self.0.borrow_mut().extend([2, g]);
        }
        fn rebuild_for(&mut self, g: u32, f: Format) -> Result<(), String> {
            assert_eq!(f, Format::Bgra8Unorm);
            self.0.borrow_mut().extend([3, g]);
            if self.1 {
                Err(String::new())
            } else {
                Ok(())
            }
        }
    }
    fn rebuild_refused(_: String) -> Refusal {
        3
    }
    fn supported(_: Format) -> Result<(), String> {
        Ok(())
    }
    struct Target {
        index: u32,
    }
    struct Seat {
        target: Target,
    }
    struct World {
        generation: u32,
        pending: Vec<u8>,
        arriving: bool,
        arrive: Option<()>,
        renderer: Option<Renderer>,
        seats: Vec<Seat>,
        seed: Option<Seed>,
        trace: Trace,
    }
    mod devices {
        pub(super) fn forget(s: &mut super::World) {
            s.trace.borrow_mut().push(7);
        }
    }
    macro_rules! call {
        ($w:expr, |$s:ident| $b:block) => {{
            let $s = $w;
            $b
        }};
    }
    impl World {
        fn healthy(&self) -> Result<(), String> {
            Ok(())
        }
        fn ready(&self) -> Result<(), Refusal> {
            Ok(())
        }
        fn seeded(&self, seed: Seed) -> bool {
            self.seed == Some(seed)
        }
        fn invalidate_view_work(&mut self) {
            self.trace.borrow_mut().push(5);
        }
        fn make_target(&mut self, i: usize, id: u32) {
            assert_eq!(id, 91 + u32::try_from(i).unwrap());
            self.trace.borrow_mut().extend([6, u32::try_from(i).unwrap()]);
        }
    }
    include!("rebuild.rs");
    pub fn record(w: &mut impl Write) {
        for &(n, views, arriving, shelved) in &[
            (16, 1, false, false),
            (17, 1, true, false),
            (18, 0, false, false),
            (19, 1, true, true),
            (u32::MAX, 3, false, true),
        ] {
            for seed in [
                None,
                Some(Seed::RebuildCommitsFirst),
                Some(Seed::RebuildForgetsHeld),
                Some(Seed::RebuildLeavesGateOpen),
            ] {
                for (native, fail) in [(false, false), (true, false), (true, true)] {
                    let trace = Trace::default();
                    let mut s = World {
                        generation: 17,
                        pending: vec![1],
                        arriving,
                        arrive: shelved.then_some(()),
                        renderer: Some(Renderer(trace.clone(), fail)),
                        seats: (0..views)
                            .map(|i| Seat {
                                target: Target { index: 91 + i },
                            })
                            .collect(),
                        seed,
                        trace,
                    };
                    let refused = if native {
                        s.rebuild_for(n, Format::Bgra8Unorm).is_err()
                    } else {
                        s.rebuild(n).is_err()
                    };
                    write!(w,"rebuild_trace {n} {views} {native} {fail} {} {} {arriving} {shelved} {} {refused} {} {} {}",
                        s.seeded(Seed::RebuildCommitsFirst),s.seeded(Seed::RebuildForgetsHeld),s.seeded(Seed::RebuildLeavesGateOpen),
                        s.generation,s.pending.is_empty(),s.arriving).unwrap();
                    for event in s.trace.borrow().iter() {
                        write!(w, " {event}").unwrap();
                    }
                    writeln!(w).unwrap();
                }
            }
        }
    }
}
mod publication {
    use exact_game_core::publish::Names;
    use std::io::Write;
    #[derive(Clone)]
    struct Publish(&'static str, u64, &'static [u8]);
    impl Publish {
        fn born(&self) -> u64 {
            self.1
        }
        fn name(&self) -> &'static str {
            self.0
        }
        fn bytes(&self) -> &[u8] {
            self.2
        }
    }
    struct PublicationChange(&'static str, Option<Publish>);
    impl PublicationChange {
        fn value(&self) -> Option<&Publish> {
            self.1.as_ref()
        }
        fn name(&self) -> &'static str {
            self.0
        }
    }
    #[derive(Default)]
    struct Work;
    impl Work {
        fn accept(&mut self) {}
        fn callback(&mut self) {}
    }
    #[derive(Default)]
    struct Reader {
        values: Vec<Publish>,
        names: Names,
        work: Work,
    }
    include!("publication.rs");
    pub fn cases(w: &mut impl Write) {
        for length in 0..4 {
            for index in 0..=length {
                for (state, changed, reset) in [
                    (false, false, false),
                    (true, false, false),
                    (true, false, true),
                    (true, true, false),
                ] {
                    let mut r = Reader::default();
                    let labels = ["b", "a", "c", "d"];
                    for name in &labels[..length] {
                        r.accept(
                            &PublicationChange(name, Some(Publish(name, 2, b"ab"))),
                            false,
                            &mut |_| {},
                        );
                    }
                    let name = labels[index];
                    let mut called = false;
                    let update =
                        state.then_some(Publish(name, 2, if changed { b"abc" } else { b"ab" }));
                    r.accept(&PublicationChange(name, update), reset, &mut |_| {
                        called = true
                    });
                    let (n, size) = r.retained();
                    let action = if !called {
                        0
                    } else if n > length {
                        1
                    } else if n == length {
                        2
                    } else if n == index {
                        3
                    } else {
                        4
                    };
                    for (j, v) in r.values.iter().enumerate() {
                        assert_eq!(r.names.get(v.name()), Some(j));
                    }
                    writeln!(
                        w,
                        "publication {state} {} {} {index} {length} {action} {n} {size}",
                        index < length,
                        reset || changed
                    )
                    .unwrap();
                }
            }
        }
    }
}
mod content {
    use exact_game_core::{data, Content};
    use std::io::Write;
    type Refusal = data::DecodeError;
    type Supplied<'a> = (Content, Vec<(u64, u64)>, &'a [u8]);
    mod refusal {
        pub fn bad_args(e: super::Refusal) -> super::Refusal {
            e
        }
        pub fn decode_error(e: super::Refusal) -> super::Refusal {
            e
        }
    }
    include!("supplied.rs");
    pub fn record(w: &mut impl Write) {
        let mut sample = 2u32.to_le_bytes().to_vec();
        for (key, bytes) in [(u64::MAX, &b"abc"[..]), (2, &b""[..])] {
            sample.extend(key.to_le_bytes());
            sample.extend((u32::try_from(bytes.len()).unwrap()).to_le_bytes());
            sample.extend(bytes);
        }
        sample.extend(b"trailing args");
        let mut cases: Vec<_> = (0..=sample.len()).map(|n| sample[..n].to_vec()).collect();
        cases.push(vec![0; 4]);
        for i in 0..sample.len() {
            let mut b = sample.clone();
            b[i] = 255;
            cases.push(b);
        }
        for b in cases {
            write!(w, "content {}", super::hex(&b)).unwrap();
            match supplied(&b) {
                Err(data::DecodeError::End { at }) => writeln!(w, " 1 {at}").unwrap(),
                Err(data::DecodeError::Invalid { at, what }) => writeln!(
                    w,
                    " {} {at}",
                    match what {
                        "a count within the bytes" => 2,
                        "a length within the bytes" => 3,
                        _ => unreachable!(),
                    }
                )
                .unwrap(),
                Err(_) => unreachable!(),
                Ok((source, keys, tail)) => {
                    write!(w, " 0 {}", b.len() - tail.len()).unwrap();
                    for (k, d) in keys {
                        let mut row = None;
                        source.each(|digest, bytes| {
                            if d == digest {
                                row = Some(super::hex(bytes))
                            }
                        });
                        write!(w, " {k} {}", row.unwrap()).unwrap();
                    }
                    writeln!(w).unwrap();
                }
            }
        }
    }
}

mod attachment {
    use super::Seed;
    use std::{cell::RefCell, io::Write, rc::Rc};
    type Trace = Rc<RefCell<Vec<u32>>>;
    type Fragment = u32;
    type Refusal = u32;
    mod refusal {
        pub fn content_error(e: u32) -> u32 {
            e
        }
    }
    struct Sim(Vec<u32>);
    impl Sim {
        fn held_moves(&mut self) -> &mut Vec<u32> {
            &mut self.0
        }
    }
    trait Tape {
        fn detach(&mut self, sim: Option<&Sim>);
        fn attach(&mut self, sim: &Sim) -> Result<(), u32>;
        fn supplies(&self) -> bool;
    }
    struct Recorder(Trace, bool, bool);
    impl Tape for Recorder {
        fn detach(&mut self, sim: Option<&Sim>) {
            self.0.borrow_mut().push(if sim.is_some() { 1 } else { 2 });
        }
        fn attach(&mut self, _: &Sim) -> Result<(), u32> {
            self.0.borrow_mut().push(4);
            if self.2 {
                Err(8)
            } else {
                Ok(())
            }
        }
        fn supplies(&self) -> bool {
            self.1
        }
    }
    struct Host {
        tape: Option<Box<dyn Tape>>,
        taped: Option<(fn(), fn(), fn())>,
        seed: Option<Seed>,
        sim: Option<Sim>,
        supplied: bool,
        poisoned: bool,
    }
    macro_rules! call {
        ($w:expr,|$s:ident| $b:block) => {{
            let $s = $w;
            $b
        }};
    }
    impl Host {
        fn taped() {}
        fn admit_taped() {}
        fn release_taped() {}
        fn seeded(&self, s: Seed) -> bool {
            self.seed == Some(s)
        }
        fn ready(&self) -> Result<(), u32> {
            Ok(())
        }
        fn sim_mut(&mut self) -> &mut Sim {
            self.sim.as_mut().unwrap()
        }
        fn suspend(&mut self, b: bool) {
            self.supplied = b;
        }
    }
    include!("attachment.rs");
    pub fn cases(w: &mut impl Write) {
        for seed in [
            None,
            Some(Seed::TapeBeforeDetach),
            Some(Seed::DetachDropsLog),
            Some(Seed::SupplyKeepsHeld),
            Some(Seed::UntapeDropsHeld),
        ] {
            for state in 0..16 {
                let old = state & 1 != 0;
                let failed = state & 2 != 0;
                let supplying = state & 4 != 0;
                let attach_failed = state & 8 != 0;
                let trace = Trace::default();
                let mut s = Host {
                    tape: None,
                    taped: None,
                    sim: Some(Sim(vec![9])),
                    poisoned: false,
                    seed,
                    supplied: false,
                };
                if old {
                    s.tape = Some(Box::new(Recorder(trace.clone(), false, attach_failed)));
                }
                let result = s.tape(|_| {
                    trace.borrow_mut().push(3);
                    if failed {
                        Err(5)
                    } else {
                        Ok(Box::new(Recorder(trace.clone(), supplying, false)))
                    }
                });
                let status = match result {
                    Ok(_) => 7,
                    Err(code) => code,
                };
                write!(
                    w,
                    "attach {old} {} {} {failed} {supplying} {} {attach_failed} {status} {} {} {}",
                    s.seeded(Seed::TapeBeforeDetach),
                    s.seeded(Seed::DetachDropsLog),
                    s.seeded(Seed::SupplyKeepsHeld),
                    s.tape.is_some(),
                    s.supplied,
                    s.sim.as_ref().unwrap().0.is_empty()
                )
                .unwrap();
                for e in trace.borrow().iter() {
                    write!(w, " {e}").unwrap();
                }
                writeln!(w).unwrap();
                trace.borrow_mut().clear();
                s.poisoned = attach_failed;
                s.sim_mut().0.push(1);
                s.supplied = true;
                let present = s.untape().is_some();
                let mut plan = u32::from(s.sim.as_ref().unwrap().0.is_empty());
                if let Some(e) = trace.borrow().first() {
                    plan |= 1 << e;
                }
                if !s.supplied {
                    plan |= 8;
                }
                writeln!(
                    w,
                    "check detach {plan} {present} true {} {} {}",
                    s.poisoned,
                    s.seeded(Seed::UntapeDropsHeld),
                    s.seeded(Seed::DetachDropsLog)
                )
                .unwrap();
            }
        }
    }
}

mod live {
    use super::Seed;
    use std::io::Write;
    mod refusal {
        pub fn invalid_frame_phase() -> u32 {
            4
        }
        pub fn invalid_report_phase() -> u32 {
            5
        }
        pub fn arriving() -> u32 {
            6
        }
    }
    struct Live {
        arriving: bool,
        show: bool,
        wall: bool,
    }
    impl Live {
        fn seeded(&self, seed: Seed) -> bool {
            match seed {
                Seed::ShowsArriving => self.show,
                Seed::WallPhase => self.wall,
                _ => false,
            }
        }
    }
    fn wall_phase() -> f32 {
        -1.
    }
    include!("live.rs");
    pub fn cases(w: &mut impl Write) {
        for phase in [
            0.,
            -0.,
            1.,
            0.5,
            -0.5,
            1.5,
            f32::INFINITY,
            f32::NAN,
            f32::from_bits(1),
            f32::from_bits(1.0f32.to_bits() + 1),
        ] {
            for bits in 0..8 {
                let (arriving, show, wall) = (bits & 1 != 0, bits & 2 != 0, bits & 4 != 0);
                let live = Live {
                    arriving,
                    show,
                    wall,
                };
                for report in [false, true] {
                    let action = if report {
                        check_report(phase)
                    } else {
                        frame(&live, phase)
                    };
                    writeln!(
                        w,
                        "check draw_request {} {report} f:{} {arriving} {show} {wall}",
                        action.unwrap_or_else(|e| e),
                        phase.to_bits()
                    )
                    .unwrap();
                }
            }
        }
    }
}

// Pin both byte encoders on the same host. These stand-ins expose exactly
// the immutable fields used by the unchanged Rust summary and encoders.
mod colours {
    use super::hex;
    use std::io::Write;
    #[derive(Clone)]
    struct LookReport {
        pixels: [u32; 2],
        tick: Tick,
        phase: f32,
        seen: Vec<Seen>,
    }
    #[derive(Clone)]
    struct Tick(u64);
    #[derive(Clone)]
    struct Seen {
        token: usize,
        overlay: bool,
        placed: Placed,
    }
    #[derive(Clone)]
    struct Placed {
        layer: i32,
        tint: [u8; 4],
        rect: [f32; 4],
        depth: f32,
    }
    include!("colours.rs");

    pub fn record(w: &mut impl Write) {
        let mut sort = exact_game_core::data::SortScratch::new();
        let rect = [0., 0., 2., 2.];
        let sets = vec![
            vec![],
            vec![
                (true, 0, 0xffaabbffu32, rect, 0.5),
                (false, 0, 0x12345678, rect, 0.5),
                (false, -1, 0x12345678, [0.5, 0.5, 1.5, 2.5], 0.75),
                (false, 0, 0, [1., 1., 0., 0.], 0.),
            ],
            vec![
                (false, i32::MAX, 3, [-0., 1e-5, 1e-4, 1e16], -1.),
                (
                    false,
                    i32::MIN,
                    1,
                    [f32::from_bits(1), -1.234e-20, 1e15, f32::MAX],
                    1.,
                ),
                (
                    false,
                    1,
                    2,
                    [f32::INFINITY, 0., f32::NEG_INFINITY, f32::NAN],
                    0.,
                ),
            ],
            vec![
                (false, 0, 99, rect, 0.),
                (false, 0, 98, rect, 0.),
                (false, 0, 97, rect, 0.),
            ],
        ];
        for (i, values) in sets.into_iter().enumerate() {
            let seen = values
                .into_iter()
                .enumerate()
                .map(|(token, (overlay, layer, tint, rect, depth))| Seen {
                    token,
                    overlay,
                    placed: Placed {
                        layer,
                        tint: tint.to_be_bytes(),
                        rect,
                        depth,
                    },
                })
                .collect();
            let report = LookReport {
                pixels: [3, 2],
                tick: Tick(if i == 1 {
                    0x1234_5678_abcd_ef01
                } else {
                    u64::MAX - i as u64
                }),
                phase: [0., 0.25, -0., 1e-7][i],
                seen,
            };
            let (sorted, table) = summary(report.clone(), &mut sort);
            write!(
                w,
                "colours {} {} {} {} {} {}",
                report.tick.0,
                report.phase.to_bits(),
                report.seen.len(),
                table.len(),
                hex(&bytes(report.clone(), &mut sort)),
                hex(&binary(report.clone(), &mut sort))
            )
            .unwrap();
            for s in report.seen {
                let p = s.placed;
                write!(
                    w,
                    " {} {} {}",
                    s.overlay as u32,
                    p.layer as u32,
                    u32::from_be_bytes(p.tint)
                )
                .unwrap();
                for v in p.rect.into_iter().chain([p.depth]) {
                    write!(w, " {}", v.to_bits()).unwrap();
                }
            }
            for s in sorted.seen {
                write!(w, " {}", s.token).unwrap();
            }
            for (rgba, n, p) in table {
                write!(
                    w,
                    " {} {}",
                    u32::from_be_bytes(rgba),
                    ((n as u64) << 32) | p.to_bits() as u64
                )
                .unwrap();
            }
            writeln!(w).unwrap();
        }
    }
}
