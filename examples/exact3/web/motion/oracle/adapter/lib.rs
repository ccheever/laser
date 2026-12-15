use exact_motion::{
    gesture::*, EngineError, LayoutCause, Property, SpringConfig, SpringDescriptor, Value,
};
use std::cell::RefCell;
#[cfg(not(harvest))]
include!(env!("BINDINGS"));
#[cfg(not(harvest))]
pub mod codec;
#[cfg(harvest)]
pub use exact_web_motion::codec;
mod events;
mod program;
#[cfg(test)]
include!("../programs.rs");
#[cfg(harvest)]
#[path = "../harvest.rs"]
mod harvest;
pub const TARGETS: [Property; 4] = [
    Property::Translate,
    Property::Scale,
    Property::Rotate,
    Property::Opacity,
];
#[cfg(test)]
mod tests {
    include!(env!("TESTS"));
}

fn value(v: &[u64]) -> Value {
    Value::four(f(v[0]), f(v[1]), f(v[2]), f(v[3]))
}
fn f(v: u64) -> f64 {
    f64::from_bits(v)
}
fn bits(v: Value) -> [u64; 4] {
    v.components().map(f64::to_bits)
}
fn result(r: &[u64]) -> Result<bool, EngineError> {
    match r[0] {
        0 => Ok(false),
        1 => Ok(true),
        2 => Err(EngineError::ClockWentBackwards),
        3 => Err(EngineError::NonFinite),
        4 => Err(EngineError::InvalidValueShape),
        5 => Err(EngineError::HoldSerialExhausted),
        _ => panic!("bad reply"),
    }
}
#[cfg(not(harvest))]
#[derive(Default)]
struct Driver {
    state: Vec<u64>,
    reply: Vec<u64>,
    edges: Vec<f64>,
}
#[cfg(not(harvest))]
impl Driver {
    fn call(&mut self, a: &[u64], t: &str) -> Vec<u64> {
        // The native host alone provides mutual exclusion across sessions.
        static SERIAL: std::sync::Mutex<u64> = std::sync::Mutex::new(1);
        let mut serial = SERIAL.lock().unwrap();
        self.reply.resize(2, 0);
        loop {
            if !self.state.is_empty() {
                self.state[1] = *serial
            }
            let n = wm_call(
                &mut self.state,
                a,
                t.as_bytes(),
                &mut self.reply,
                &mut self.edges,
            )
            .unwrap();
            if n == u32::MAX - 1 {
                self.edges
                    .resize(usize::try_from(self.reply[0]).unwrap(), 0.);
                continue;
            }
            assert_ne!(n, u32::MAX, "motion request exceeds the K address space");
            if n != 0 {
                if a[0] != 0 {
                    *serial = self.state[1]
                }
                return self.reply[..n as usize].to_vec();
            }
            self.state
                .resize(usize::try_from(self.reply[0]).unwrap(), 0);
            self.reply
                .resize(usize::try_from(self.reply[1]).unwrap(), 0);
        }
    }
}
#[cfg(harvest)]
use harvest::Driver;

struct Engine(RefCell<Driver>);
impl Engine {
    fn send(&self, req: &[u64], text: &str) -> Vec<u64> {
        let mut a = req.to_vec();
        a.resize(a.len().max(17), 0);
        self.0.borrow_mut().call(&a, text)
    }
    fn value(&self, n: u64, p: Property) -> Option<Value> {
        let r = self.send(&[22, n, 0, p as _], "");
        (r[0] == 1).then(|| value(&r[1..]))
    }
    fn spring_descriptor(&self, n: u64, p: Property) -> Option<SpringDescriptor> {
        let r = self.send(&[23, n, 0, p as _], "");
        (r[0] == 1).then(|| SpringDescriptor {
            start: f(r[1]),
            from: value(&r[2..]),
            target: value(&r[6..]),
            velocity: value(&r[10..]),
            config: SpringConfig {
                stiffness: f(r[14]),
                damping: f(r[15]),
                mass: f(r[16]),
            },
        })
    }
}
pub struct Motion {
    engine: Engine,
}
impl Default for Motion {
    fn default() -> Self {
        Self::new()
    }
}
impl Motion {
    pub fn new() -> Self {
        let m = Self {
            engine: Engine(RefCell::new(Driver::default())),
        };
        m.req(&[0]);
        m
    }
    fn req(&self, a: &[u64]) -> Vec<u64> {
        self.engine.send(a, "")
    }
    pub fn transitions(&mut self, n: u64, t: &str) -> bool {
        self.engine.send(&[1, n], t)[0] != 0
    }
    pub fn observe(
        &mut self,
        n: u64,
        v: [f64; 7],
        speed: Option<Value>,
        now: f64,
    ) -> Result<(), EngineError> {
        self.observe_with_cause(n, v, speed, LayoutCause::Application, now)
    }
    pub fn observe_with_cause(
        &mut self,
        n: u64,
        v: [f64; 7],
        speed: Option<Value>,
        cause: LayoutCause,
        now: f64,
    ) -> Result<(), EngineError> {
        let mut a = vec![2, n, now.to_bits(), 0];
        a.extend(v.map(f64::to_bits));
        a.push(speed.is_some() as _);
        a.extend(bits(speed.unwrap_or(Value::ZERO)));
        a.push(cause as _);
        result(&self.req(&a)).map(drop)
    }
    pub fn height(&mut self, n: u64, h: f64, t: f64) -> Result<(), EngineError> {
        result(&self.req(&[3, n, t.to_bits(), 0, h.to_bits()])).map(drop)
    }
    pub fn retire_height(&mut self, n: u64) -> bool {
        self.req(&[4, n])[0] == 1
    }
    pub fn remove(&mut self, n: u64) {
        self.req(&[5, n]);
    }
    pub fn set_visible(&mut self, n: u64, v: bool) {
        self.req(&[6, n, 0, v as _]);
    }
    pub fn is_visible(&self, n: u64) -> bool {
        self.req(&[7, n])[0] == 1
    }
    pub fn set_still(&mut self, v: bool) {
        self.req(&[8, 0, 0, v as _]);
    }
    pub fn is_still(&self) -> bool {
        self.req(&[9])[0] == 1
    }
    fn val(&self, op: u64, n: u64, t: f64, p: u64, v: Value) -> Vec<u64> {
        let mut a = vec![op, n, t.to_bits(), p];
        a.extend(bits(v));
        self.req(&a)
    }
    pub fn begin(
        &mut self,
        n: u64,
        p: Property,
        v: Value,
        t: f64,
    ) -> Result<Option<(u64, Value)>, EngineError> {
        let r = self.val(10, n, t, p as _, v);
        Ok(result(&r)?.then(|| (r[1], value(&r[2..]))))
    }
    pub fn begin_pair(
        &mut self,
        n: u64,
        v: [f64; 3],
        t: f64,
    ) -> Result<Option<(u64, u64, [f64; 3])>, EngineError> {
        let r = self.val(11, n, t, 0, Value::four(v[0], v[1], v[2], 0.));
        Ok(result(&r)?.then(|| (r[1], r[2], [f(r[3]), f(r[4]), f(r[5])])))
    }
    pub fn update_pair(&mut self, n: u64, v: [f64; 3], t: f64) -> Result<bool, EngineError> {
        result(&self.val(12, n, t, 0, Value::four(v[0], v[1], v[2], 0.)))
    }
    pub fn update(&mut self, n: u64, v: Value, t: f64) -> Result<bool, EngineError> {
        result(&self.val(13, n, t, 0, v))
    }
    pub fn track(&mut self, n: u64, t: f64, v: Value) -> bool {
        self.val(14, n, t, 0, v)[0] == 1
    }
    pub fn measured(&self, n: u64, t: f64) -> Value {
        let r = self.req(&[15, n, t.to_bits()]);
        Value::new(f(r[1]), f(r[2]))
    }
    pub fn end(&mut self, n: u64, v: Option<Value>, t: f64) -> Result<bool, EngineError> {
        result(&self.val(16, n, t, v.is_none() as _, v.unwrap_or(Value::ZERO)))
    }
    pub fn held(&self, n: u64) -> Option<(u64, Property)> {
        let r = self.req(&[17, n]);
        (r[0] == 1).then(|| (r[1], codec::property_from_u32(r[2] as _).unwrap()))
    }
    pub fn live(&self, n: u64) -> bool {
        self.held(n).is_some()
    }
    pub fn lower(&mut self, t: f64, out: &mut Vec<f64>) -> Result<(), EngineError> {
        let r = self.req(&[18, 0, t.to_bits()]);
        result(&r)?;
        out.extend(r[1..].iter().copied().map(f));
        Ok(())
    }
    pub fn settle_time(&self) -> Option<f64> {
        let t = f(self.req(&[19])[1]);
        (t != -1.).then_some(t)
    }
    pub fn pan_sample(&mut self, n: u32, first: bool, x: f64, y: f64, ms: f64) {
        self.req(&[
            20,
            n as _,
            ms.to_bits(),
            first as _,
            x.to_bits(),
            y.to_bits(),
        ]);
    }
    pub fn pan_release(&mut self, n: u32, ms: f64) -> Value {
        let r = self.req(&[21, n as _, ms.to_bits()]);
        Value::new(f(r[1]), f(r[2]))
    }
    pub fn register_gesture_program(
        &mut self,
        program: GestureProgram,
    ) -> Result<ProgramId, GestureError> {
        let a = program::pack(&program);
        #[cfg(not(harvest))]
        let r = self.req(&a);
        #[cfg(harvest)]
        let r = self.engine.0.borrow_mut().register(&a, program);
        gesture_ok(&r)?;
        Ok(ProgramId(r[1] as _))
    }
    pub fn register_gesture_dsl(
        &mut self,
        n: u64,
        dsl: &str,
    ) -> Result<Vec<ProgramId>, GestureError> {
        let r = self.engine.send(&[31, n], dsl);
        gesture_ok(&r)?;
        Ok(r[1..].iter().map(|v| ProgramId(*v as _)).collect())
    }
    pub fn gesture_touch_action(&self, n: u64) -> TouchAction {
        TouchAction::from_bits(self.req(&[32, n])[1] as _)
    }
    pub fn gesture_pointer(
        &mut self,
        p: PointerSample,
        hit: &[u64],
    ) -> Result<Vec<GestureProgramEvent>, GestureError> {
        let mut a = vec![
            33,
            p.pointer_id as _,
            p.time_s.to_bits(),
            p.phase as _,
            p.x.to_bits(),
            p.y.to_bits(),
            p.edge.leading.to_bits(),
            p.edge.trailing.to_bits(),
            u64::try_from(hit.len()).unwrap(),
        ];
        a.extend(hit);
        unpack(&self.req(&a))
    }
    pub fn gesture_advance(&mut self, t: f64) -> Result<Vec<GestureProgramEvent>, GestureError> {
        unpack(&self.req(&[34, 0, t.to_bits()]))
    }
    pub fn gesture_next_deadline(&self) -> Option<f64> {
        let t = f(self.req(&[35])[1]);
        (t != -1.).then_some(t)
    }
    pub fn remove_gesture_program(&mut self, id: ProgramId) -> Vec<GestureProgramEvent> {
        unpack(&self.req(&[36, id.0 as _])).unwrap()
    }
    pub fn gesture_cancel_node(&mut self, node: u64) -> Vec<GestureProgramEvent> {
        unpack(&self.req(&[37, node])).unwrap()
    }
}
// The Rust type borrows static strings. Intern each member of the finite
// K diagnostic table once, retaining the exact bytes K returned.
fn reason(r: &[u64]) -> &'static str {
    static TABLE: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());
    let bytes = r[1..].iter().map(|x| *x as u8).collect();
    let message = String::from_utf8(bytes).unwrap();
    let mut table = TABLE.lock().unwrap();
    if let Some(&known) = table.iter().find(|&&x| x == message) {
        return known;
    }
    let entry = message.leak();
    table.push(entry);
    entry
}
fn gesture_ok(r: &[u64]) -> Result<(), GestureError> {
    match r[0] {
        1 => Ok(()),
        2 => Err(GestureError::InvalidSample(reason(r))),
        3 => Err(GestureError::UnobservedSlot {
            node: r[1],
            property: codec::property_from_u32(r[2] as _).unwrap(),
        }),
        4 => Err(GestureError::RecognizerLimitExceeded),
        5 => Err(GestureError::ContactLimitExceeded),
        6 => Err(GestureError::ConflictingRelation(reason(r))),
        7 => Err(GestureError::CyclicRelation),
        8 => Err(GestureError::DepthExceeded),
        0 => Err(GestureError::InvalidSpec(reason(r))),
        _ => panic!("invalid gesture reply"),
    }
}
fn unpack(r: &[u64]) -> Result<Vec<GestureProgramEvent>, GestureError> {
    gesture_ok(r)?;
    use GestureCommitKind::*;
    use GestureProgramEvent::*;
    let mut evs = vec![];
    for row in r[1..].chunks_exact(12) {
        let program_id = ProgramId(row[1] as _);
        let node = row[2];
        let property = codec::property_from_u32(row[3] as _).unwrap();
        let k = row[4] as usize;
        let x = f(row[6]);
        let y = f(row[7]);
        evs.push(match row[0] {
            0 => Lifecycle {
                program_id,
                node,
                property,
                kind: [
                    GestureEventKind::Began,
                    GestureEventKind::Changed,
                    GestureEventKind::Ended,
                    GestureEventKind::Cancelled,
                ][k],
                committed_target: (row[5] & 1 != 0)
                    .then(|| Value::four(x, y, f(row[10]), f(row[11]))),
                committed: row[5] & 2 != 0,
                velocity: [f(row[8]), f(row[9])],
            },
            1 => Present {
                program_id,
                node,
                property,
                value: value(&row[6..]),
            },
            2 => Haptic(HapticCue {
                node,
                kind: [
                    HapticKind::Selection,
                    HapticKind::ImpactLight,
                    HapticKind::ImpactMedium,
                    HapticKind::Commit,
                ][k],
            }),
            3 => Commit(GestureCommit {
                node,
                kind: match k {
                    0 => SwipeRight,
                    1 => SwipeLeft,
                    2 => DetentRelease {
                        target: x,
                        velocity: y,
                    },
                    3 => HeightRelease {
                        height: x,
                        velocity: y,
                    },
                    4 => TransformRelease {
                        x,
                        y,
                        scale: f(row[8]),
                        vx: f(row[9]),
                        vy: f(row[10]),
                        vscale: f(row[11]),
                    },
                    5 => DoubleTap,
                    6 => LongPress,
                    7 => PanRelease { vx: x, vy: y },
                    _ => panic!(),
                },
            }),
            _ => panic!(),
        });
    }
    Ok(evs)
}
