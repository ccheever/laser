//! Path snapshot references for external readers.
use super::{k, Engine, Live, Slot};
use crate::path::PathValue;
use crate::property::{Property, Value};
use crate::transition::{Curve, Running};
use std::sync::Arc;
// DECLARATIONS
impl Engine {
    /// Replace or remove an observed path.
    pub fn observe_path(&mut self, node: u64, path: Option<PathValue>) {
        (self.links.observe_path)(self, node, path)
    }
    pub(super) fn observe_path_full(&mut self, node: u64, path: Option<PathValue>) {
        let key = (node, Property::D);
        let track = self.paths.get(&node);
        let run = self.slots.get(&key).and_then(Slot::running);
        let list = self.transitions.get(&node);
        let matching = list.and_then(|t| t.matching(Property::D));
        let same = track.is_some_and(|t| Some(t.target.as_ref()) == path.as_ref());
        let request = k::motion_engine_observe_path(
            path.as_ref().is_some_and(PathValue::is_finite),
            track.is_some(),
            same,
            list.is_some(),
            matching.is_some(),
            run.is_some(),
        )
        .unwrap();
        let now = self.sample_time();
        let current = match request {
            4 => {
                let t = track.unwrap();
                Some(Arc::new(
                    t.from.lerp(&t.target, run.unwrap().sample(now).value.x),
                ))
            }
            5 => Some(track.unwrap().target.clone()),
            _ => None,
        };
        let reverse =
            track.is_some_and(|t| Some(t.reversing_adjusted_start.as_ref()) == path.as_ref());
        let snapshot = k::motion_path_snapshot(
            matching.is_some_and(|t| t.starts()),
            current
                .as_deref()
                .zip(path.as_ref())
                .is_some_and(|(x, y)| x.interpolable(y)),
            current.as_deref() == path.as_ref(),
            matches!(run.map(|r| &r.curve), Some(Curve::Easing { .. })),
            reverse,
        )
        .unwrap();
        let edit = k::motion_path_edits(
            request,
            snapshot.origin != 0,
            self.slots.get(&key).is_some(),
        )
        .unwrap();
        let mut next = None;
        let mut curve = None;
        if edit & 128 != 0 {
            let choices = [path.map(Arc::new), current, track.map(|t| t.target.clone())];
            let fetch = |i: u32| choices[i as usize].as_ref().unwrap().clone();
            next = Some(PathTrack {
                target: fetch(snapshot.target),
                from: fetch(snapshot.origin),
                reversing_adjusted_start: fetch(snapshot.reversing_adjusted_start),
            });
            if snapshot.origin != 0 {
                let (progress, shortening) = run.map_or((0., 1.), |r| {
                    (r.easing_progress(now), r.reversing_shortening)
                });
                let factor = k::motion_path_shortening(
                    snapshot.reversing_adjusted_start,
                    progress,
                    shortening,
                )
                .unwrap();
                let d = matching.unwrap().governing(Property::D);
                let mut r = Running::start(
                    &d,
                    Value::ZERO,
                    Value::scalar(1.),
                    Value::ZERO,
                    now,
                    Value::ZERO,
                    factor,
                );
                r.pending = self.start_on_frame.then_some(now);
                curve = Some(r);
            }
        }
        if edit & 1 != 0 {
            self.paths.remove(&node);
        }
        if edit & 2 != 0 {
            self.played.remove(&key);
        }
        if edit & 4 != 0 {
            self.running.remove(&key);
        }
        if edit & 8 != 0 {
            self.pending.remove(&key);
        }
        if edit & 16 != 0 {
            self.slots.remove(&key);
        }
        if edit & 32 != 0 {
            self.dirty.remove(&key);
        }
        if edit & 64 != 0 {
            self.dirty.insert(key);
        }
        if let Some(t) = next {
            self.paths.insert(node, t);
        }
        if let Some(r) = curve {
            if r.pending.is_some() {
                self.pending.insert(key);
            }
            let presented = r.sample(now).value;
            self.keep(
                key,
                Slot {
                    target: Value::scalar(1.),
                    live: Some(Box::new(Live {
                        presented,
                        running: Some(r),
                        owner: None,
                    })),
                },
            );
            self.running.insert(key);
        }
    }
    /// Command endpoints during an active path change.
    pub fn path_ends(&self, node: u64) -> Option<(Arc<PathValue>, Arc<PathValue>)> {
        let track = self.paths.get(&node);
        let run = self.slots.get(&(node, Property::D)).and_then(Slot::running);
        if !k::motion_engine_path_ends(track.is_some(), run.is_some()).unwrap() {
            return None;
        }
        Some((track?.from.clone(), track?.target.clone()))
    }
    /// Current path on the engine's carrier.
    pub fn presented_path(&self, node: u64) -> Option<PathValue> {
        let slot = self.slots.get(&(node, Property::D));
        let track = self.paths.get(&node);
        let fraction = k::motion_engine_presented_path(
            track.is_some(),
            slot.and_then(Slot::running).is_some(),
            slot.map_or(0., |s| s.presented().x),
        )
        .unwrap();
        if !fraction.present {
            return None;
        }
        Some(track?.from.lerp(&track?.target, fraction.value))
    }
}
