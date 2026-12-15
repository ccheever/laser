use super::*;
use crate::k::*;
use exact_engine_api::*;
pub struct Loaded<E: Engine, C = ()> {
    pub engine: E,
    pub loader: Loader<E::Capability>,
    pub faults: faults::Faults,
    h: Vec<u64>,
    records: Vec<Turn>,
    #[cfg(test)]
    pub(crate) seed_skip_prune_refused: bool,
    turn_count: C,
}
impl<E: Engine> Loaded<E> {
    pub fn new(engine: E, faults: faults::Faults, body_ceiling: usize) -> Self {
        Self::with_counter(engine, faults, body_ceiling, ())
    }
    pub fn with_turn_count<C: Fn(&E) -> usize>(
        engine: E,
        faults: faults::Faults,
        body_ceiling: usize,
        turn_count: C,
    ) -> Loaded<E, C> {
        Loaded::with_counter(engine, faults, body_ceiling, turn_count)
    }
}
impl<E: Engine, C> Loaded<E, C> {
    fn with_counter(engine: E, faults: faults::Faults, bound: usize, turn_count: C) -> Self {
        Self {
            engine,
            loader: Loader::new(bound),
            faults,
            h: vec![0; 7],
            records: vec![],
            turn_count,
            #[cfg(test)]
            seed_skip_prune_refused: false,
        }
    }
    pub fn retained_refused_len(&self) -> usize {
        self.h[6] as usize
    }
    pub fn now(&self) -> Time {
        self.h[0]
    }
    pub fn set_now(&mut self, now: Time) {
        loader_clock(&mut self.h, now, false).unwrap();
    }
    fn pump(&mut self, held: &mut usize) -> Vec<(Exchange, Verdict)> {
        let now = self.now();
        self.faults.clock(now);
        self.loader
            .state
            .pump_ready(&mut self.engine, &mut self.faults, now, held)
    }
    pub fn settle(&mut self, now: Time) -> faults::Settled {
        loader_clock(&mut self.h, now, true).unwrap();
        let mut held = 0;
        let mut step = loader_drive(0, 0).unwrap();
        let mut result = faults::Settled::default();
        loop {
            match step {
                1 => {
                    self.pump(&mut held);
                }
                2 => result = self.faults.settle(now),
                3 => {
                    for (x, r) in result.completed.drain(..) {
                        self.loader.complete(&x, r, now);
                    }
                    self.pump(&mut held);
                }
                _ => return result,
            }
            step = loader_drive(step, result.completed.len() as u32).unwrap();
        }
    }
}
trait CountTurns<E> {
    fn count(&self, engine: &E) -> u64;
}

impl<E: Engine> CountTurns<E> for () {
    fn count(&self, engine: &E) -> u64 {
        engine.next_turn_index()
    }
}

impl<E, C: Fn(&E) -> usize> CountTurns<E> for C {
    fn count(&self, engine: &E) -> u64 {
        self(engine) as u64
    }
}

impl<E: Engine, C: CountTurns<E>> Engine for Loaded<E, C> {
    type Capability = Exchange;
    fn info(c: &Exchange) -> CapabilityInfo {
        c.info()
    }
    fn post(&mut self, event: Event) -> Verdict {
        self.engine.post(event)
    }
    fn run(&mut self) -> Verdict {
        self.engine.run()
    }
    fn sync(&mut self, question: Question) -> Result<Answered, Verdict> {
        self.engine.sync(question)
    }
    fn resize(&mut self, viewport: Viewport) -> Verdict {
        self.engine.resize(viewport)
    }
    fn refuse(&mut self, shown: exact_engine_api::Acknowledgement) -> Verdict {
        self.engine.refuse(shown)
    }
    fn acknowledge(&mut self, shown: Acknowledgement) -> Verdict {
        self.engine.acknowledge(shown)
    }
    fn completions_held(&self) -> bool {
        self.engine.completions_held()
    }

    fn deliver(&mut self, x: &Exchange, r: Reply) -> Verdict {
        let mut held = 0;
        self.pump(&mut held);
        let v = self.loader.complete(x, r, self.now());
        if loader_drive(4, v as u32).unwrap() == 4 {
            let at = self.turn_count.count(&self.engine);
            self.h.resize(9 + 2 * self.records.len(), 0);
            let index = loader_refuse(&mut self.h, at).unwrap();
            self.records.push(Turn {
                index,
                cause: Cause::Deliver(x.info().ticket),
                writes: vec![],
                reads: vec![],
                verdict: v,
                released: vec![],
                cancelled: vec![],
                url: self.engine.url(),
                arrival: None,
            });
            return v;
        }
        self.faults.forget(x);
        self.pump(&mut held)
            .into_iter()
            .find(|(e, _)| e.same(x))
            .map_or(Verdict::Ended, |(_, v)| v)
    }
    fn take_work(&mut self) -> Vec<Work<Exchange>> {
        self.pump(&mut 0);
        self.faults.take_started()
    }
    fn take_cancelled(&mut self) -> Vec<Ticket> {
        self.pump(&mut 0);
        self.faults
            .take_aborted()
            .iter()
            .map(|e| e.info().ticket)
            .collect()
    }
    fn take_revision(&mut self) -> Result<Option<Revision>, String> {
        self.engine.take_revision()
    }
    fn open(&mut self, url: &str) -> Result<String, Refusal> {
        self.engine.open(url)
    }
    fn url(&self) -> String {
        self.engine.url()
    }

    fn turns(&self, from: u64) -> Vec<Turn> {
        let start = loader_engine_from(&self.h, from, false).unwrap();
        let engine = self.engine.turns(start);
        let ids = engine.iter().map(|t| t.index).collect::<Vec<_>>();
        let mut order = vec![0; 2 * (ids.len() + self.records.len())];
        let n = loader_turns(&self.h, &ids, from, &mut order).unwrap();
        order[..n as usize]
            .chunks_exact(2)
            .map(|p| {
                let i = p[0] as usize;
                let mut t = if i < engine.len() {
                    engine[i].clone()
                } else {
                    self.records[i - engine.len()].clone()
                };
                t.index = p[1];
                t
            })
            .collect()
    }
    fn next_turn_index(&self) -> u64 {
        loader_next(&self.h, self.turn_count.count(&self.engine)).unwrap()
    }
    fn forget_turns(&mut self, before: u64) {
        let total = self.next_turn_index();
        if total == 0 {
            return;
        }
        let b = loader_engine_from(&self.h, before, true).unwrap();
        self.engine.forget_turns(b);
        #[cfg(test)]
        if self.seed_skip_prune_refused {
            return;
        }
        let n = loader_prune(
            &mut self.h,
            before,
            total,
            b,
            self.turn_count.count(&self.engine),
        )
        .unwrap();
        self.records.drain(..n as usize);
        self.h.truncate(7 + 2 * self.records.len());
        if n > 0 && self.records.len() <= 2 {
            self.records.shrink_to(4);
            self.h.shrink_to(15);
        }
    }
}
impl<E: KeptAnswers, C: CountTurns<E>> KeptAnswers for Loaded<E, C> {
    fn open_kept(&mut self, url: &str, kept: &[u8]) -> Result<String, Refusal> {
        self.engine.open_kept(url, kept)
    }

    fn take_kept(&mut self) -> Option<Vec<u8>> {
        self.engine.take_kept()
    }
}
