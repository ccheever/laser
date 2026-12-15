use crate::actionability::group_owner_actionability;
use crate::{AdvanceOutcome, FactValue, Observation, StopReason, MAX_LOOK_OWNERS_REPORTED};
use exact_game_core::Owner;

#[derive(Default)]
pub struct Wire(pub Vec<u8>);
impl Wire {
    pub(super) fn number(&mut self, n: u64) {
        self.0.extend(n.to_le_bytes());
    }
    pub(super) fn flag(&mut self, b: bool) {
        self.0.push(b as u8);
    }
    pub(super) fn count(&mut self, n: usize) {
        self.0.extend(u32::try_from(n).unwrap().to_le_bytes());
    }
    pub(super) fn string(&mut self, s: &str) {
        crate::clock::field(&mut self.0, s.as_bytes());
    }
    fn fact(&mut self, v: Option<&FactValue>) {
        match v {
            Some(FactValue::Bool(b)) => {
                self.0.push(0);
                self.flag(*b);
            }
            Some(FactValue::Int(n)) => {
                self.0.push(1);
                self.number(*n as u64);
            }
            Some(FactValue::Milli(n)) => {
                self.0.push(2);
                self.number(*n as u64);
            }
            Some(FactValue::Text(s)) => {
                self.0.push(3);
                self.string(s);
            }
            None => self.0.push(4),
        }
    }
    fn facts(&mut self, values: &[(String, FactValue)]) {
        self.count(values.len());
        for (k, v) in values {
            self.string(k);
            self.fact(Some(v));
        }
    }
    pub(super) fn owner(&mut self, owner: &Owner) {
        match owner {
            Owner::Entity(e) => {
                self.0.push(0);
                self.number(e.index.into());
                self.number(e.generation.into());
            }
            Owner::Instance { scope, key } => {
                self.0.push(1);
                self.number(scope.0.into());
                self.number(scope.1.into());
                crate::clock::field(&mut self.0, key);
            }
        }
    }
    pub fn advance(&mut self, o: &AdvanceOutcome, obs: Option<&Observation>) {
        self.number(o.start_tick.0);
        self.number(o.end_tick.0);
        self.number(o.ticks_run);
        self.number(o.world_hash);
        match &o.stopped_by {
            StopReason::CompletedSteps => self.0.push(0),
            StopReason::Event { name, tick } => {
                self.0.push(1);
                self.string(name);
                self.number(tick.0);
            }
            StopReason::PausedBecame(b) => {
                self.0.push(2);
                self.flag(*b);
            }
            StopReason::Paused => self.0.push(3),
            StopReason::FactChanged { key, before, after } => {
                self.0.push(4);
                self.string(key);
                self.fact(before.as_ref());
                self.fact(after.as_ref());
            }
            StopReason::FactThreshold { key, value } => {
                self.0.push(5);
                self.string(key);
                self.fact(Some(value));
            }
            StopReason::BudgetReached { max_ticks } => {
                self.0.push(6);
                self.number(*max_ticks);
            }
        }
        self.flag(obs.is_some());
        if let Some(obs) = obs {
            self.observation(obs);
        }
    }
    pub fn observation(&mut self, o: &Observation) {
        self.number(o.tick.0);
        self.flag(o.paused);
        self.number(o.world_hash);
        self.number(o.total_ticks_run);
        self.number(o.dropped_events);
        for entries in [&o.held_actions, &o.active_gestures] {
            self.count(entries.len());
            for (p, s) in entries {
                self.number(*p as u64);
                self.string(s);
            }
        }
        self.count(o.active_pointers.len());
        for (p, v) in &o.active_pointers {
            self.number(*p as u64);
            self.number(*v as u64);
        }
        self.count(o.checkpoints.len());
        for k in &o.checkpoints {
            self.string(k);
        }
        self.flag(o.facts.is_some());
        if let Some(f) = &o.facts {
            self.facts(f);
        }
        self.flag(o.facts_delta.is_some());
        if let Some(d) = &o.facts_delta {
            self.flag(d.since_tick.is_some());
            if let Some(t) = d.since_tick {
                self.number(t.0);
            }
            self.facts(&d.added);
            self.count(d.changed.len());
            for (k, a, b) in &d.changed {
                self.string(k);
                self.fact(Some(a));
                self.fact(Some(b));
            }
            self.count(d.removed.len());
            for s in &d.removed {
                self.string(s);
            }
        }
        self.flag(o.events.is_some());
        if let Some(events) = &o.events {
            self.count(events.len());
            for (t, s) in events {
                self.number(t.0);
                self.string(s);
            }
        }
        self.flag(o.looks.is_some());
        if let Some(looks) = &o.looks {
            for x in looks.view_size_px {
                self.number(x as u64);
            }
            self.number(looks.seen.len() as u64);
            self.number(looks.rejected.len() as u64);
            let (rows, truncated) = group_owner_actionability(looks, MAX_LOOK_OWNERS_REPORTED);
            self.count(rows.len());
            for r in rows {
                self.owner(&r.owner);
                for x in r.rect_px {
                    self.0.extend(x.to_le_bytes());
                }
                self.flag(r.actionable);
                self.flag(r.action_point_px.is_some());
                if let Some(p) = r.action_point_px {
                    for x in p {
                        self.0.extend(x.to_le_bytes());
                    }
                }
                self.flag(r.occlusion_checked);
                self.flag(r.occluded);
            }
            self.flag(truncated);
        }
        self.flag(o.audio.is_some());
        if let Some(a) = o.audio {
            self.0.extend(a.peak_dbfs.to_le_bytes());
            self.0.extend(a.rms_dbfs.to_le_bytes());
            self.number(a.clipped_samples);
            self.flag(a.silent);
        }
        self.flag(o.screenshot_png.is_some());
        if let Some(png) = &o.screenshot_png {
            crate::clock::field(&mut self.0, png);
        }
    }
    #[cfg(not(stock))]
    pub(super) fn render(&self, kind: u32) -> String {
        let mut dst = vec![0; self.0.len() * 2 + 512];
        loop {
            let n = pt::pt_render(kind, &self.0, &mut dst).unwrap();
            if n > 0 {
                dst.truncate(usize::try_from(n).unwrap());
                return String::from_utf8(dst).unwrap();
            }
            assert!(dst.len() < self.0.len() * 12 + 1024);
            dst.resize(dst.len() * 2, 0);
        }
    }
}
