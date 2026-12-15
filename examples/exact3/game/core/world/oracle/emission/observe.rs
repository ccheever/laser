use exact_game_core::*;
use exact_game_core::data::{DecodeError, Reader, Writer};
use std::any::Any;
use std::cell::RefCell;
use std::panic::{catch_unwind, AssertUnwindSafe};

const SOUND: CueKind = CueKind::named("registered");
const MISSING: CueKind = CueKind::named("not.登録");
components! { cues: [SOUND] }

struct Probe;
impl Capability for Probe {
    fn name(&self) -> &'static str { "emission-probe" }
    fn checkpoint(&self) -> Box<dyn Any> { Box::new(()) }
    fn checkpoint_cost(&self) -> Cost { Cost::Bytes(0) }
    fn restore(&mut self, _: &dyn Any) {}
    fn save(&self, _: &mut Writer) {}
    fn load(&mut self, _: &mut Reader) -> Result<(), DecodeError> { Ok(()) }
    fn as_any(&self) -> &dyn Any { self }
    fn as_any_mut(&mut self) -> &mut dyn Any { self }
}

thread_local! { static OBSERVED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) }; }

fn issue(w: &World, frozen: bool) {
    for (event, kind) in [(0, SOUND), (1, SOUND), (1, MISSING), (2, SOUND)] {
        let entity = Entity { index: 42, generation: 1 };
        let outcome = catch_unwind(AssertUnwindSafe(|| match event {
            0 => w.emit("note", 7u32),
            1 => { w.cue(kind, Some(entity), 3u32); }
            _ => w.teleport(entity),
        }));
        let refusal = match outcome {
            Ok(()) => "-".to_owned(),
            Err(p) => p.downcast_ref::<String>().cloned()
                .or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap(),
        };
        let known = u8::from(kind.id == SOUND.id);
        OBSERVED.with(|rows| rows.borrow_mut().push(format!("{event} {} {known} {} {refusal}", u8::from(frozen), kind.name)));
    }
}

struct Sample;
impl Game for Sample {
    type Args = ();
    fn registration() -> Registration {
        Registration::new().list(list()).capability_with_boundary(None, |_| Box::new(Probe), |_, w| issue(w, true))
    }
    fn setup(w: &mut World, _: &()) { issue(w, false); }
    fn tick(w: &mut World, _: &Input, _: &()) { issue(w, false); }
}

pub fn observe() -> String {
    OBSERVED.with(|rows| rows.borrow_mut().clear());
    let mut sim = Sim::new::<Sample>((), 42, Identity::default()).unwrap();
    let initial = sim.counters();
    sim.reset_counters();
    sim.step(1);
    let counters = sim.counters();
    let mut result = OBSERVED.with(|rows| rows.borrow().join("\n"));
    result.push_str(&format!("\ncounts {} {}\n", initial.messages() + counters.messages(), initial.cues() + counters.cues()));
    result
}

fn main() { print!("{}", observe()); }
