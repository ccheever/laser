use super::*;
use exact_game_replay::{Error as ReplayError, History};
use exact_game_session::{Tape, core::data::refusal::Fragment};
use std::{collections::VecDeque, rc::Rc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TickSample {
    pub tick_index: u64,
    pub duration_ns: u64,
    pub hash: Option<u64>,
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct WorkCounters {
    pub observer_visits: u64,
    pub frame_encodes: u64,
}
pub use slots::MAX_TIMING_SAMPLES;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameTimingSample {
    pub frame_index: u64,
    pub frame_ns: u64,
    pub ticks_run: u32,
    pub present_skipped: bool,
    pub render_scale: RenderScale,
    pub memory_pressure: Level,
    pub thermal_pressure: Level,
}
#[derive(Clone, Default, Debug)]
pub struct FrameTimingLog {
    view: VecDeque<FrameTimingSample>,
    cursor: [u64; 3],
}
impl FrameTimingLog {
    pub fn push(&mut self, sample: FrameTimingSample) {
        if hw_timing(&mut self.cursor, false).unwrap() == 1 {
            self.view.pop_front();
        }
        self.view.push_back(sample);
    }
    pub fn samples(&self) -> &VecDeque<FrameTimingSample> {
        &self.view
    }
    pub fn len(&self) -> usize {
        self.cursor[0] as usize
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn total_recorded(&self) -> u64 {
        self.cursor[1]
    }
    pub fn dropped(&self) -> u64 {
        self.cursor[2]
    }
    pub fn clear(&mut self) {
        if hw_timing(&mut self.cursor, true).unwrap() == 2 {
            self.view.clear();
        }
    }
}
struct Recorder(History);
impl Tape for Recorder {
    fn input(&mut self, sim: &mut Sim, event: InputEvent) -> Result<(), Fragment> {
        self.0.input(sim, event).map_err(ReplayError::into_fragment)
    }
    fn before(&mut self, sim: &mut Sim) -> Result<(), Fragment> {
        self.0.before(sim).map_err(ReplayError::into_fragment)
    }
    fn after(&mut self, sim: &mut Sim) -> Result<(), Fragment> {
        self.0.after(sim).map_err(ReplayError::into_fragment)
    }
    fn detach(&mut self, sim: Option<&Sim>) {
        self.0.detach(sim)
    }
    fn attach(&mut self, sim: &Sim) -> Result<(), Fragment> {
        self.0.attach(sim).map_err(ReplayError::into_fragment)
    }
}
#[derive(Default)]
pub(super) struct Dev {
    names: Vec<u64>,
    pub(super) too_many: bool,
    stats: [u64; 2],
    callback: Option<Box<dyn FnMut(TickSample)>>,
    timing: FrameTimingLog,
    tape: [u64; 1],
    work: Option<Rc<Cell<WorkCounters>>>,
    linear: bool,
    fault: bool,
    pub(super) saved: [u64; 1],
}
impl HostedWorld {
    pub fn observe(
        &mut self,
        ticks: impl IntoIterator<Item = u64>,
        report: impl FnMut(TickSample) + 'static,
    ) {
        let src: Vec<u64> = ticks.into_iter().collect();
        self.dev.too_many = room(0, src.len()).is_err();
        if self.dev.too_many {
            return;
        }
        let mut names = vec![0; src.len()];
        let n = hw_names(&src, &mut vec![0; src.len()], &mut names).unwrap();
        names.truncate(n as usize);
        self.dev.names = names;
        self.dev.stats = [0; 2];
        self.dev.callback = Some(Box::new(report));
        self.install(11);
    }
    #[cfg(debug_assertions)]
    pub fn observe_work(&mut self, cell: Rc<Cell<WorkCounters>>) {
        self.dev.work = Some(cell);
    }
    #[cfg(debug_assertions)]
    pub fn seed_linear_observer_history(&mut self) {
        self.dev.linear = true;
    }
    #[cfg(debug_assertions)]
    pub fn seed_restored_occupancy_fault(&mut self) {
        self.dev.fault = true;
    }
    pub fn frame_timing_log(&self) -> &FrameTimingLog {
        &self.dev.timing
    }
    pub fn frame_timing_log_mut(&mut self) -> &mut FrameTimingLog {
        &mut self.dev.timing
    }
    pub fn with_tape_recorder(mut self) -> Result<Self, Refusal> {
        self.enable_tape_recorder()?;
        Ok(self)
    }
    pub fn enable_tape_recorder(&mut self) -> Result<(), Refusal> {
        self.session
            .tape(|s| {
                Ok(Box::new(Recorder(
                    History::start(s, None).map_err(ReplayError::into_fragment)?,
                )) as Box<dyn Tape>)
            })
            .map_err(sr)?;
        hw_tape(&mut self.dev.tape, 4, true).unwrap();
        Ok(())
    }
    pub fn export_capsule(&mut self) -> Result<Vec<u8>, Refusal> {
        let t = &mut self.dev.tape;
        if hw_tape(t, 0, true).unwrap() == 5 {
            return Err(err(
                "no tape recorder installed; call with_tape_recorder or enable_tape_recorder first",
            ));
        }
        let tape = self.session.untape();
        if hw_tape(t, 1, tape.is_some()).unwrap() == 6 {
            return Err(err("tape recorder was already detached"));
        }
        let owned = (tape.unwrap() as Box<dyn std::any::Any>).downcast::<Recorder>();
        if hw_tape(t, 2, owned.is_ok()).unwrap() == 7 {
            return Err(err(
                "active session tape is not a HostedWorld capsule recorder",
            ));
        }
        let mut owned = owned.ok().unwrap();
        let bytes = owned
            .0
            .capsule()
            .map(|c| c.encode())
            .map_err(|e| Refusal(format!("export capsule failed: {:?}", e.refusal())));
        if hw_tape(t, 3, bytes.is_ok()).unwrap() == 4 {
            let r = self.session.tape(|s| {
                owned.attach(s)?;
                Ok(owned as Box<dyn Tape>)
            });
            hw_tape(t, 4, r.is_ok()).unwrap();
            r.map_err(sr)?;
        }
        bytes
    }
}
fn counted(previous: u64, add: u64) -> u64 {
    let mut total = [previous];
    if !hw_count(&mut total, add).unwrap() {
        panic!("attempt to add with overflow");
    }
    total[0]
}
impl Dev {
    pub(super) fn count(&self, visits: u64, frames: u64) {
        if let Some(cell) = &self.work {
            let old = cell.get();
            cell.set(WorkCounters {
                observer_visits: counted(old.observer_visits, visits),
                frame_encodes: counted(old.frame_encodes, frames),
            })
        }
    }
    #[inline(never)]
    pub(super) fn report(
        &mut self,
        session: &mut Session,
        duration_ns: u64,
    ) -> Result<(), Refusal> {
        let tick_index = session
            .next_tick()
            .expect("a completed tick has a live world")
            .0;
        let named = hw_observe(&self.names, tick_index, self.linear, &mut self.stats).unwrap();
        self.count(self.stats[1], 0);
        let hash = named.then(|| session.hash().map_err(sr)).transpose()?;
        (self.callback.as_mut().unwrap())(TickSample {
            tick_index,
            duration_ns,
            hash,
        });
        Ok(())
    }
    pub(super) fn occupancy(&mut self, ticks: u64, entries: usize) -> usize {
        hw_report(ticks, entries as u64, self.fault, &mut self.saved).unwrap() as usize
    }
    pub(super) fn record(&mut self, w: &mut Slots, frame_ns: u64) {
        let levels = [Level::Nominal, Level::Fair, Level::Serious, Level::Critical];
        self.timing.push(FrameTimingSample {
            frame_ns,
            frame_index: self.timing.total_recorded(),
            ticks_run: u32::try_from(w[EXECUTED])
                .expect("tick count is bounded by the session clock"),
            present_skipped: hw_sample(w).unwrap(),
            render_scale: scale(w[SCALE]),
            memory_pressure: levels[w[MEMORY] as usize],
            thermal_pressure: levels[w[THERMAL] as usize],
        })
    }
}
