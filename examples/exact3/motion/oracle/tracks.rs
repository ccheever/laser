#[cfg(test)]
mod tracks_probe {
    use super::super::*;
    use crate::{Animations, Keyframes, PathValue};
    // ROWS
    fn bit(v: bool) -> f64 {
        v as u8 as f64
    }
    fn emit(id: u8, r: &[f64]) {
        let mut raw = vec![id, r.len().try_into().unwrap()];
        for x in r {
            raw.extend(x.to_bits().to_le_bytes());
        }
        println!(
            "TRACK {}",
            raw.iter().map(|b| format!("{b:02x}")).collect::<String>()
        );
    }
    fn value(r: &mut Vec<f64>, v: Value) {
        r.extend([v.x, v.y, v.z, v.w, bit(v.oklab)]);
    }
    fn state(e: &Engine, key: (u64, Property)) -> f64 {
        let s = e.slots.get(&key);
        let v = [
            e.paths.contains_key(&key.0),
            e.played.contains(&key),
            e.running.contains(&key),
            e.pending.contains(&key),
            s.is_some(),
            e.dirty.contains(&key),
            s.and_then(Slot::running).is_some(),
            s.and_then(Slot::owner).is_some(),
        ];
        v.into_iter()
            .enumerate()
            .fold(0u32, |m, (i, b)| m | ((b as u32) << i)) as f64
    }
    impl Engine {
        fn record_observe_path(&mut self, node: u64, path: Option<PathValue>) {
            let key = (node, Property::D);
            let track = self.paths.get(&node);
            let run = self.slots.get(&key).and_then(Slot::running);
            let decl = self.transitions.get(&node);
            let matched = decl.and_then(|d| d.matching(Property::D));
            let now = self.sample_time();
            let valid = path.as_ref().is_some_and(PathValue::is_finite);
            let target = track.map(|t| t.target.clone());
            let current = track.map(|t| {
                if let Some(r) = run {
                    t.from.lerp(&t.target, r.sample(now).value.x)
                } else {
                    (*t.target).clone()
                }
            });
            let mut args = vec![
                state(self, key),
                bit(valid),
                bit(target.as_deref() == path.as_ref()),
                bit(decl.is_some()),
                bit(matched.is_some()),
                bit(matched.is_some_and(|t| t.starts())),
                bit(current
                    .as_ref()
                    .zip(path.as_ref())
                    .is_some_and(|(c, p)| c.interpolable(p))),
                bit(current == path),
                bit(run.is_some_and(|r| matches!(&r.curve, Curve::Easing { .. }))),
                bit(track.map(|t| t.reversing_adjusted_start.as_ref()) == path.as_ref()),
                run.map_or(0., |r| r.easing_progress(now)),
                run.map_or(1., |r| r.reversing_shortening),
                bit(self.start_on_frame),
            ];
            self.observe_path(node, path.clone());
            let track = self.paths.get(&node);
            let slot = self.slots.get(&key);
            let run = slot.and_then(Slot::running);
            args.extend([
                state(self, key),
                bit(self.path_ends(node).is_some()),
                bit(self.presented_path(node).is_some()),
                bit(self.played_path(node).is_some()),
                run.map_or(0., |r| r.reversing_shortening),
                bit(track.map(|t| t.target.as_ref()) == path.as_ref()),
                bit(track.map(|t| t.from.as_ref()) == current.as_ref()),
                bit(track.map(|t| t.reversing_adjusted_start.as_ref()) == target.as_deref()),
                bit(track.map(|t| t.reversing_adjusted_start.as_ref()) == current.as_ref()),
                bit(track
                    .is_some_and(|t| t.from == t.target && t.target == t.reversing_adjusted_start)),
            ]);
            emit(0, &args);
        }
        fn record_spring_descriptor(&self, node: u64, p: Property) -> Option<SpringDescriptor> {
            let slot = self.slots.get(&(node, p));
            let row = EngineRow::new(slot);
            let d = self.spring_descriptor(node, p);
            let mut args = row.data.to_vec();
            args.extend([self.sample_time(), bit(d.is_some())]);
            if let Some(d) = &d {
                value(&mut args, d.from);
                value(&mut args, d.target);
                value(&mut args, d.velocity);
                args.extend([d.start, d.config.stiffness, d.config.damping, d.config.mass]);
            }
            emit(1, &args);
            d
        }
        fn record_play_transition(&mut self, node: u64, p: Property) -> Option<PlayedTransition> {
            let key = (node, p);
            let before = state(self, key);
            let row = EngineRow::new(self.slots.get(&key));
            let preview = self.transition(node, p);
            let ends = self.transition_ends(node, p);
            let now = self.sample_time();
            let played = self.play_transition(node, p);
            let mut args = row.data.to_vec();
            args.extend([
                now,
                before,
                state(self, key),
                bit(preview.is_some()),
                bit(played.is_some()),
                bit(ends.is_some()),
            ]);
            if let Some(e) = ends {
                value(&mut args, e.from);
                value(&mut args, e.to);
                args.extend([e.start, bit(e.waits)]);
            }
            if let Some((p, wait)) = preview {
                args.extend([
                    bit(matches!(&p.curve, PlayedCurve::Frames { .. })),
                    p.start,
                    bit(wait),
                ]);
            }
            if let Some(played) = &played {
                value(&mut args, played.from);
                value(&mut args, played.to);
                args.extend([
                    played.start,
                    bit(self.value(node, p) == self.target(node, p)),
                ]);
            }
            emit(2, &args);
            played
        }
        fn record_reclaim_transition(&mut self, node: u64, p: Property) -> bool {
            self.recover(node, p, true)
        }
        fn record_reclaim_played(&mut self, node: u64, p: Property) -> bool {
            self.recover(node, p, false)
        }
        fn recover(&mut self, node: u64, p: Property, restore: bool) -> bool {
            let key = (node, p);
            let before = state(self, key);
            let prior = self.value(node, p);
            let run = self.slots.get(&key).and_then(Slot::running);
            let sample = run.map(|r| r.sample(self.sample_time()));
            let result = if restore {
                self.reclaim_transition(node, p)
            } else {
                self.reclaim_played(node, p)
            };
            let after = self.value(node, p);
            emit(
                3,
                &[
                    before,
                    bit(restore),
                    bit(sample.as_ref().is_some_and(|s| s.done)),
                    bit(result),
                    state(self, key),
                    bit(after == prior),
                    bit(after == self.target(node, p)),
                    bit(after == sample.map(|s| s.value)),
                ],
            );
            result
        }
        fn record_advance(&mut self, now: f64) -> Result<(), EngineError> {
            let played: Vec<_> = self
                .played
                .iter()
                .map(|&key| {
                    let run = self.slots.get(&key).and_then(Slot::running);
                    (
                        key,
                        state(self, key),
                        run.is_some_and(|r| r.sample(now.max(self.shown)).done),
                    )
                })
                .collect();
            let result = self.advance(now);
            if result.is_ok() {
                for (key, prior, done) in played {
                    emit(4, &[prior, bit(done), state(self, key)]);
                }
            }
            result
        }
    }
    #[test]
    fn replay_ownership() {
        let mut seed = 51723u64;
        let mut rand = || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            seed
        };
        for i in 0..96 {
            let mut e = Engine::new();
            let p = Property::Opacity;
            let node = rand();
            let affected = |v| Change {
                node,
                property: p,
                value: Value::scalar(v),
                velocity: None,
            };
            e.set_transitions(node, Transitions::parse("all 1s linear").unwrap())
                .unwrap();
            e.set_start_on_frame(i % 3 == 0, 0.).unwrap();
            e.observe(affected(0.)).unwrap();
            e.observe(affected(1.)).unwrap();
            e.advance((rand() % 500) as f64 / 1000.).unwrap();
            e.record_play_transition(node, p);
            e.frame();
            if i % 4 < 2 {
                // Reclaim after a presented frame has passed the deadline,
                // before the next input advance can retire the key.
                e.shown = 2.;
            }
            if i % 5 == 0 {
                e.record_advance(3.).unwrap();
            }
            if i % 2 == 0 {
                e.record_reclaim_played(node, p);
            } else {
                e.record_reclaim_transition(node, p);
            }
        }
        let mut e = Engine::new();
        e.record_play_transition(0, Property::D);
        e.set_transitions(1, Transitions::parse("all 1s linear").unwrap())
            .unwrap();
        let line = |x| {
            PathValue(vec![crate::PathCommand {
                verb: b'L',
                args: [x, 0., 0., 0., 0., 0., 0.],
            }])
        };
        e.record_observe_path(1, Some(line(0.)));
        e.record_observe_path(1, Some(line(4.)));
        e.frame();
        e.record_observe_path(1, Some(PathValue(vec![])));
        e.record_observe_path(0, Some(PathValue(vec![])));
        e.record_observe_path(0, None);
        e.record_observe_path(0, None);
    }
    // CASES
}
