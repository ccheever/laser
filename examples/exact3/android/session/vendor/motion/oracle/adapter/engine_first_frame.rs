//! Project the clock, pending curves and plays into K's frame step.
use super::{k, Engine, EngineError, Property};
impl Engine {
    /// Later of the input and presentation clocks.
    pub fn sample_time(&self) -> f64 {
        k::motion_engine_sample_time(self.now, self.shown).unwrap()
    }
    /// Whether an observed start waits for presentation.
    pub fn starts_on_frame(&self) -> bool {
        k::motion_engine_starts_on_frame(self.start_on_frame).unwrap()
    }
    /// Change the start rule and drain waiting starts on takeover.
    pub fn set_start_on_frame(&mut self, on: bool, at: f64) -> Result<Vec<u64>, EngineError> {
        let mut times = [self.now, self.shown];
        let action =
            k::motion_engine_set_start_on_frame(self.start_on_frame, on, self.now, at, &mut times)
                .unwrap();
        if action == u32::MAX {
            return Err(EngineError::NonFinite);
        }
        [self.now, self.shown] = times;
        let nodes = if action & 2 != 0 {
            self.start_pending(at, action & 4 != 0)?
        } else {
            vec![]
        };
        self.shown = times[1];
        self.start_on_frame = action & 1 != 0;
        Ok(nodes)
    }
    /// Publish waiting starts and sample the frame.
    pub fn present_frame(&mut self, frame: f64) -> Result<Vec<u64>, EngineError> {
        self.start_pending(frame, false)
    }
    fn start_pending(&mut self, frame: f64, all: bool) -> Result<Vec<u64>, EngineError> {
        let shown = k::motion_engine_present_frame(self.shown, frame, all).unwrap();
        if !shown.present {
            return Err(EngineError::NonFinite);
        }
        self.shown = shown.value;
        for key in std::mem::take(&mut self.pending) {
            if let Some(r) = self
                .slots
                .get_mut(&key)
                .and_then(|slot| slot.live.as_mut())
                .and_then(|live| live.running.as_mut())
            {
                if let Some(begin) = r.pending {
                    let step = k::motion_frame_start(
                        all,
                        false,
                        false,
                        begin,
                        frame,
                        r.start,
                        f64::NAN,
                        0.,
                        0,
                    )
                    .unwrap();
                    if step.present {
                        r.start = step.value;
                        r.pending = None
                    } else {
                        self.pending.insert(key);
                    }
                }
            }
        }
        self.start_clocks(frame, all);
        let mut started = Vec::new();
        let nodes: Vec<_> = if all {
            self.animations.keys()
        } else {
            self.animating.iter()
        }
        .copied()
        .collect();
        for node in nodes {
            let culled = self.culled.contains(&node);
            let origin = self.clock_origin(node).unwrap_or(f64::NAN);
            let Some(plays) = self.animations.get_mut(&node) else {
                continue;
            };
            let mut changed = false;
            for play in plays.iter_mut() {
                let a = &play.animation;
                let hidden = !k::motion_frame_dirty(culled, a.end_time()).unwrap();
                let step = k::motion_frame_start(
                    all,
                    hidden,
                    play.clock_wait,
                    play.pending.unwrap_or(f64::NAN),
                    frame,
                    play.start,
                    origin,
                    a.duration,
                    a.direction as u32,
                )
                .unwrap();
                if step.present {
                    play.start = step.value;
                    play.pending = None;
                    play.clock_wait = false;
                    changed = true;
                }
            }
            if changed {
                for play in plays {
                    if k::motion_frame_dirty(culled, play.animation.end_time()).unwrap() {
                        for p in play.animation.keyframes.properties() {
                            self.dirty.insert((node, p));
                        }
                    }
                }
                self.schedule_animations(node);
                started.push(node);
            }
        }
        self.advance(self.now)?;
        Ok(started)
    }
    /// Return the absolute start if the curve is running and has started.
    pub fn curve_start(&self, node: u64, p: Property) -> Option<f64> {
        let run = self.slots.get(&(node, p))?.running()?;
        let v = k::motion_engine_curve_start(run.start, run.pending.is_some()).unwrap();
        v.present.then_some(v.value)
    }
    /// Completion of the most recent exit group.
    pub fn exit_end(&self, node: u64, count: usize) -> Option<f64> {
        let rows: Vec<_> = self
            .animations
            .get(&node)?
            .iter()
            .flat_map(|p| {
                [
                    p.start,
                    p.animation.end_time(),
                    p.pending.is_some() as u32 as f64,
                ]
            })
            .collect();
        let v = k::motion_engine_exit_end(count.try_into().unwrap_or(u32::MAX), &rows).unwrap();
        v.present.then_some(v.value)
    }
}
