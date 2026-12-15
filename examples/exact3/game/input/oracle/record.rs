//! Record method calls made by the original integration tests. The stock
//! crate alone computes results. A trace follows one owner across moves.
use exact_game_core::data::refusal::Argument;
use exact_game_core::{InputEvent, InputKind, Player, Pointer, Tick};
use std::{
    fs::OpenOptions,
    io::Write,
    panic::{catch_unwind, AssertUnwindSafe},
    sync::atomic::{AtomicUsize, Ordering},
};
pub use stock::*;
static SERIAL: AtomicUsize = AtomicUsize::new(0);
#[derive(Clone, Debug)]
struct Trace(String);
fn player(p: Option<Player>) -> u32 {
    p.map_or(256, |p| p.0 as u32)
}
fn words(v: u64) -> [u32; 2] {
    [v as u32, (v >> 32) as u32]
}
fn ptr(p: Pointer) -> Vec<u32> {
    let mut v = vec![
        p.view,
        p.phase as u32,
        p.position[0] as u32,
        p.position[1] as u32,
        p.view_size[0],
        p.view_size[1],
        p.ray.is_some() as u32,
    ];
    if let Some(r) = p.ray {
        v.extend(r.origin.into_iter().chain(r.direction).map(|i| i as u32))
    }
    v.resize(13, 0);
    v
}
fn events(ev: &[InputEvent]) -> Vec<u32> {
    let mut v = vec![ev.len() as u32];
    for e in ev {
        v.extend(words(e.at.0));
        v.push(e.player.0 as u32);
        let (tag, s, xy) = match &e.kind {
            InputKind::Pressed(s) => (1, s, [0, 0]),
            InputKind::Released(s) => (2, s, [0, 0]),
            InputKind::Axis(s, xy) => (3, s, xy.map(f32::to_bits)),
            InputKind::Pointer(p) => {
                v.push(4);
                v.extend(ptr(*p));
                continue;
            }
            _ => unreachable!(),
        };
        v.push(tag);
        v.extend(xy);
        v.push(s.len() as u32);
        v.extend(s.bytes().map(u32::from));
    }
    v
}
#[derive(Default)]
struct Call {
    op: u32,
    id: u64,
    tick: u64,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    s: String,
    t: String,
    payload: Vec<u32>,
}
fn op(n: u32) -> Call {
    Call {
        op: n,
        ..Default::default()
    }
}
fn at(n: u32, id: ConnectionId, tick: Tick) -> Call {
    Call {
        id: id.0,
        tick: tick.0,
        ..op(n)
    }
}
impl Trace {
    fn new() -> Self {
        let n = SERIAL.fetch_add(1, Ordering::Relaxed);
        Self(format!(
            "{}/{}-{:04}-{}",
            std::env::var("TRACES").unwrap(),
            std::env::var("SUITE").unwrap(),
            n,
            std::thread::current()
                .name()
                .unwrap_or("main")
                .replace("::", "_")
        ))
    }
    fn save(&self, c: Call, status: u32, v: &[u32], text: &str) {
        let mut data = Vec::new();
        for i in [c.op, c.a, c.b, c.c, c.d]
            .into_iter()
            .chain(words(c.id))
            .chain(words(c.tick))
            .chain([
                c.s.len() as u32,
                c.t.len() as u32,
                c.payload.len() as u32,
                status,
                v.len() as u32,
                text.len() as u32,
            ])
        {
            data.extend(i.to_le_bytes());
        }
        data.extend(c.s.as_bytes());
        data.extend(c.t.as_bytes());
        for x in c.payload.iter().chain(v) {
            data.extend(x.to_le_bytes());
        }
        data.extend(text.as_bytes());
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.0)
            .unwrap();
        f.write_all(&data).unwrap();
    }
    fn error(&self, c: Call, e: HubError) {
        let mut v = vec![];
        let f = match c.d {
            1 => e.into_fragment_seeded(RefusalFault::Sentence),
            2 => e.into_fragment_seeded(RefusalFault::Arguments),
            _ => e.into_fragment(),
        };
        let sentence = f.to_string();
        for arg in f.data.arguments {
            match arg {
                Argument::Unsigned(n) => {
                    v.extend([0, 2]);
                    v.extend(words(n))
                }
                Argument::Float(b) => v.extend([1, 1, b]),
                Argument::Owned(s) => {
                    v.extend([2, s.len() as u32]);
                    v.extend(s.bytes().map(u32::from))
                }
                _ => unreachable!(),
            }
        }
        self.save(c, f.data.code[1..].parse().unwrap(), &v, &sentence);
    }
    fn reply(&self, c: Call, res: &Result<Vec<InputEvent>, HubError>) {
        match res {
            Ok(e) => self.save(c, 0, &events(e), ""),
            Err(e) => self.error(c, e.clone()),
        }
    }
}
#[derive(Debug)]
pub struct Bindings(stock::Bindings, Trace, u32);
impl PartialEq for Bindings {
    fn eq(&self, b: &Self) -> bool {
        self.0 == b.0
    }
}
impl Clone for Bindings {
    fn clone(&self) -> Self {
        Self::parse(&self.0.to_text()).unwrap()
    }
}
impl Bindings {
    pub fn new() -> Self {
        Self::parse("").unwrap()
    }
    pub fn parse(s: &str) -> Result<Self, BindingError> {
        Self::get(s, None)
    }
    pub fn parse_seeded(s: &str, f: BindingsFault) -> Result<Self, BindingError> {
        Self::get(s, Some(f))
    }
    fn get(s: &str, f: Option<BindingsFault>) -> Result<Self, BindingError> {
        let tr = Trace::new();
        let r = match f {
            Some(f) => stock::Bindings::parse_seeded(s, f),
            None => stock::Bindings::parse(s),
        };
        let c = Call {
            a: f.map_or(0, |f| f as u32 + 1),
            s: s.into(),
            ..op(1)
        };
        let seed = c.a;
        match &r {
            Ok(b) => tr.save(c, 0, &[], &b.to_text()),
            Err(e) => tr.error(c, HubError::Bindings(e.clone())),
        }
        r.map(|b| Self(b, tr, seed))
    }
    fn bound(&mut self, c: Call, r: Result<(), BindingError>) -> Result<&mut Self, BindingError> {
        match &r {
            Ok(()) => self.1.save(c, 0, &[], ""),
            Err(e) => self.1.error(c, HubError::Bindings(e.clone())),
        }
        r.map(|_| self)
    }
    pub fn bind_action(&mut self, p: Player, n: &str, s: &str) -> Result<&mut Self, BindingError> {
        let r = self.0.bind_action(p, n, s).map(drop);
        self.bound(
            Call {
                a: p.0.into(),
                s: n.into(),
                t: s.into(),
                ..op(2)
            },
            r,
        )
    }
    pub fn bind_axis(
        &mut self,
        p: Player,
        n: &str,
        s: &str,
        f: AxisConfig,
    ) -> Result<&mut Self, BindingError> {
        let r = self.0.bind_axis(p, n, s, f).map(drop);
        self.bound(
            Call {
                a: p.0.into(),
                b: 1,
                c: f.dead_zone.to_bits(),
                id: f.scale.to_bits() as u64,
                s: n.into(),
                t: s.into(),
                ..op(2)
            },
            r,
        )
    }
    pub fn bind_composite(
        &mut self,
        p: Player,
        n: &str,
        k: [&str; 4],
        f: AxisConfig,
    ) -> Result<&mut Self, BindingError> {
        let r = self.0.bind_composite(p, n, k, f).map(drop);
        self.bound(
            Call {
                a: p.0.into(),
                b: 2,
                c: f.dead_zone.to_bits(),
                id: f.scale.to_bits() as u64,
                s: n.into(),
                t: k.join(" "),
                ..op(2)
            },
            r,
        )
    }
    pub fn to_text(&self) -> String {
        let t = self.0.to_text();
        self.1.save(op(3), 0, &[], &t);
        t
    }
    pub fn wants_gamepad(&self, p: Player) -> bool {
        let m = self.0.wants_gamepad(p) as u32
            + 2 * self.0.wants_wheel_travel(p) as u32
            + 4 * self.0.wants_wheel(p) as u32
            + 8 * self.0.wants_pointer(p) as u32;
        self.1.save(
            Call {
                a: p.0.into(),
                ..op(4)
            },
            0,
            &[m],
            "",
        );
        m & 1 != 0
    }
    pub fn unbind_player(&mut self, p: Player) {
        self.0.unbind_player(p);
        self.1.save(
            Call {
                a: p.0.into(),
                ..op(5)
            },
            0,
            &[],
            &self.0.to_text(),
        )
    }
}
pub struct Hub(stock::Hub, Trace);
impl Hub {
    pub fn new(b: Bindings) -> Self {
        // Canonical text drops a zero dead zone. For a literal negative
        // zero, index the recorded bind calls in place to retain its sign.
        let mut signed_zero = false;
        b.0.each(|_, _, _, cfg| {
            signed_zero |= cfg.is_some_and(|c| c.dead_zone.to_bits() == 0x80000000);
        });
        if signed_zero {
            b.1.save(op(30), 0, &[], "");
            return Self(stock::Hub::new(b.0), b.1);
        }
        let tr = Trace::new();
        tr.save(
            Call {
                s: b.to_text(),
                a: b.2,
                ..op(10)
            },
            0,
            &[],
            "",
        );
        Self(stock::Hub::new(b.0), tr)
    }
    pub fn inject_fault(&mut self, f: HubFault) {
        self.0.inject_fault(f);
        self.1.save(
            Call {
                a: 1 + f as u32,
                ..op(11)
            },
            0,
            &[],
            "",
        )
    }
    pub fn join(
        &mut self,
        id: ConnectionId,
        device: Device,
        p: Option<Player>,
        t: Tick,
    ) -> Result<(), HubError> {
        let c = Call {
            a: player(p),
            b: device.kind as u32,
            s: device.name.clone(),
            ..at(12, id, t)
        };
        let r = self.0.join(id, device, p, t);
        self.1.reply(c, &r.clone().map(|_| vec![]));
        r
    }
    pub fn reassign(
        &mut self,
        id: ConnectionId,
        p: Option<Player>,
        t: Tick,
    ) -> Result<Vec<InputEvent>, HubError> {
        let r = self.0.reassign(id, p, t);
        self.1.reply(
            Call {
                a: player(p),
                ..at(13, id, t)
            },
            &r,
        );
        r
    }
    pub fn leave(&mut self, id: ConnectionId, t: Tick) -> Result<Vec<InputEvent>, HubError> {
        let r = self.0.leave(id, t);
        self.1.reply(at(14, id, t), &r);
        r
    }
    pub fn rebind(&mut self, b: Bindings, t: Tick) -> Result<Vec<InputEvent>, HubError> {
        let c = Call {
            s: b.to_text(),
            a: b.2,
            tick: t.0,
            ..op(15)
        };
        let r = self.0.rebind(b.0, t);
        self.1.reply(c, &r);
        r
    }
    pub fn lost(&mut self, id: ConnectionId, t: Tick) -> Vec<InputEvent> {
        self.deliver(at(16, id, t), |h| h.lost(id, t))
    }
    fn deliver(
        &mut self,
        c: Call,
        f: impl FnOnce(&mut stock::Hub) -> Vec<InputEvent>,
    ) -> Vec<InputEvent> {
        match catch_unwind(AssertUnwindSafe(|| f(&mut self.0))) {
            Ok(v) => {
                self.1.save(c, 0, &events(&v), "");
                v
            }
            Err(e) => {
                let s = e.downcast_ref::<String>().unwrap();
                let last: u64 = s
                    .split("precedes ")
                    .nth(1)
                    .unwrap()
                    .split(';')
                    .next()
                    .unwrap()
                    .parse()
                    .unwrap();
                let mut args = vec![0, 2];
                args.extend(words(c.tick));
                args.extend([0, 2]);
                args.extend(words(last));
                let code = if c.op == 16 { 401 } else { 400 };
                self.1.save(c, code, &args, s);
                std::panic::resume_unwind(e)
            }
        }
    }
    pub fn raw(&mut self, id: ConnectionId, e: RawEvent, t: Tick) -> Vec<InputEvent> {
        let mut c = at(17, id, t);
        (c.a, c.b, c.c) = match &e {
            RawEvent::Key { code, down } => {
                c.s = code.clone();
                (0, *down as u32, 0)
            }
            RawEvent::GamepadButton { button, down } => (1, *button as u32, *down as u32),
            RawEvent::GamepadAxis { axis, value } => (2, *axis as u32, value.to_bits()),
            RawEvent::PointerButton { button, down } => (3, *button as u32, *down as u32),
            RawEvent::Pointer(p) => {
                c.payload = ptr(*p);
                (4, 0, 0)
            }
            RawEvent::Motion([x, y]) => (5, *x as u32, *y as u32),
            RawEvent::Wheel([x, y]) => (6, *x as u32, *y as u32),
            RawEvent::WheelTravel([x, y]) => (7, x.to_bits(), y.to_bits()),
        };
        if t.0 == u64::MAX && matches!(c.a, 5 | 7) {
            let mut out = vec![];
            if let Err(panic) =
                catch_unwind(AssertUnwindSafe(|| self.0.raw_into(id, e, t, &mut out)))
            {
                let msg = *panic.downcast_ref::<&str>().unwrap();
                assert_eq!(msg, "attempt to add with overflow");
                assert!(out.is_empty());
                self.1.save(c, 3, &events(&out), msg);
                std::panic::resume_unwind(panic);
            }
            self.1.save(c, 0, &events(&out), "");
            return out;
        }
        self.deliver(c, |h| h.raw(id, e, t))
    }
    pub fn holding(&self, t: Tick) -> Vec<InputEvent> {
        let v = self.0.holding(t);
        self.1.save(
            Call {
                tick: t.0,
                ..op(18)
            },
            0,
            &events(&v),
            "",
        );
        v
    }
    pub fn let_go(&mut self, p: Player, s: &str) {
        self.0.let_go(p, s);
        self.1.save(
            Call {
                a: p.0.into(),
                s: s.into(),
                ..op(19)
            },
            0,
            &[],
            "",
        )
    }
    pub fn down(&self, id: ConnectionId, k: &Control) -> bool {
        let v = self.0.down(id, k);
        self.1.save(
            Call {
                id: id.0,
                s: k.as_str().into(),
                ..op(20)
            },
            0,
            &[v as u32],
            "",
        );
        v
    }
    pub fn binding_visits(&self) -> usize {
        let v = self.0.binding_visits();
        self.1.save(op(21), 0, &[v as u32], "");
        v
    }
    pub fn player_of(&self, id: ConnectionId) -> Option<Player> {
        let v = self.0.player_of(id);
        self.1
            .save(Call { id: id.0, ..op(22) }, 0, &[player(v)], "");
        v
    }
    pub fn prompt(&self, p: Player, s: &str) -> Option<Prompt> {
        let v = self.0.prompt(p, s);
        self.1.save(
            Call {
                a: p.0.into(),
                s: s.into(),
                ..op(23)
            },
            0,
            &[v.as_ref().map_or(3, |p| p.kind as u32)],
            v.as_ref().map_or("", |p| &p.control),
        );
        v
    }
}
pub fn quantize(v: f32) -> f32 {
    let q = stock::quantize(v);
    Trace::new().save(
        Call {
            a: v.to_bits(),
            ..op(6)
        },
        0,
        &[q.to_bits()],
        "",
    );
    q
}

pub fn capture_error(e: HubError) {
    let tr = Trace::new();
    for d in 0..3 {
        let c = match &e {
            HubError::Bindings(BindingError::InvalidAxis(dz, b)) => Call {
                a: if *dz { *b } else { 0 },
                b: if *dz { 1f32.to_bits() } else { *b },
                d,
                ..op(7)
            },
            HubError::Bindings(BindingError::InvalidTarget(s)) => Call {
                s: s.clone(),
                t: "Space".into(),
                d,
                ..op(2)
            },
            HubError::Bindings(BindingError::Parse(..)) => Call {
                s: "p0 action".into(),
                d,
                ..op(1)
            },
            HubError::Bindings(BindingError::Ambiguous(_, a, ..)) => Call {
                s: if a == "KeyW" {
                    "p0 composite move KeyW KeyW KeyA KeyD"
                } else {
                    "p0 action jump Space\np0 action fire Space"
                }
                .into(),
                d,
                ..op(1)
            },
            HubError::DuplicateConnection(id) => Call {
                id: id.0,
                d,
                ..op(8)
            },
            HubError::UnknownConnection(id) => Call {
                id: id.0,
                d,
                ..op(9)
            },
            HubError::OutOfOrder(at, last) => Call {
                id: last.0,
                tick: at.0,
                d,
                ..op(24)
            },
            _ => unreachable!(),
        };
        tr.error(c, e.clone())
    }
}
pub fn validation() {
    for scale in [
        1024.0001,
        -1024.0001,
        1e37,
        f32::MAX,
        -1024.,
        -1.,
        1.,
        1024.,
        0.,
        f32::NEG_INFINITY,
    ] {
        let c = Call {
            b: scale.to_bits(),
            ..op(7)
        };
        match AxisConfig::new(0., scale) {
            Ok(_) => Trace::new().save(c, 0, &[], ""),
            Err(e) => Trace::new().error(c, HubError::Bindings(e)),
        }
    }
    for x in [
        f32::MAX,
        -f32::MAX,
        65536.,
        -65536.,
        0.,
        0.5,
        1. / 256.,
        -1. / 256.,
        f32::INFINITY,
        f32::NAN,
    ] {
        quantize(x);
    }
    for s in ["jump#alt", "jump\nalt", " jump", "jump "] {
        let _ = Bindings::new().bind_action(Player(0), s, "Space");
    }
    for s in ["KeySpace", "Left", "left", "keyspace", "", "F+1"] {
        let _ = Bindings::new().bind_action(Player(0), "ring", s);
    }
    let long = "x".repeat(1_000_000);
    let text = BindingError::UnknownControl(long.clone()).to_string();
    Trace::new().save(
        Call {
            a: long.len() as u32,
            ..op(25)
        },
        402,
        &[],
        &text,
    );
    let tr = Trace::new();
    for s in Control::ALL.split_whitespace() {
        let mut near = s.to_owned();
        near.insert(s.len() / 2, '+');
        for name in [s, &near] {
            let accepted = Control::parse(name).is_ok()
                || AxisSource::parse(name).is_some()
                || name == POINTER_MOTION
                || name == "WheelTravel";
            tr.save(
                Call {
                    s: name.into(),
                    ..op(26)
                },
                0,
                &[accepted as u32],
                "",
            )
        }
    }
}
impl Hub {
    pub fn let_go_contact(&mut self, p: Player, v: u32) {
        self.0.let_go_contact(p, v);
        self.1.save(
            Call {
                a: p.0.into(),
                b: v,
                ..op(27)
            },
            0,
            &[],
            "",
        )
    }
    pub fn observe(&self, id: ConnectionId, view: u32) {
        self.1.save(
            Call {
                id: id.0,
                a: view,
                ..op(28)
            },
            0,
            &[self.0.has_contact(id, view) as u32],
            "",
        );
        for a in GamepadAxis::ALL {
            self.1.save(
                Call {
                    id: id.0,
                    a: *a as u32,
                    ..op(29)
                },
                0,
                &[self.0.axis(id, *a).to_bits()],
                "",
            );
        }
    }
}
