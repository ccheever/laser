#[cfg(test)]
mod playback_probe {
    use super::*;
    use crate::{Animations, Keyframes};
    pub(super) fn yes(value: bool) -> f64 {
        value as u8 as f64
    }
    pub(super) fn emit(id: u8, values: &[f64]) {
        let mut row = vec![id, values.len().try_into().unwrap()];
        for &x in values {
            row.extend(x.to_bits().to_le_bytes());
        }
        println!(
            "PLAYBACK {}",
            row.iter().map(|b| format!("{b:02x}")).collect::<String>()
        );
    }
    fn val(x: Option<f64>) -> f64 {
        x.unwrap_or(f64::NAN)
    }
    impl Engine {
        fn capture_set_animation_clock(&mut self, node: u64, name: Option<&str>) {
            let old = self.animation_clock(node).map(str::to_owned);
            self.set_animation_clock(node, name);
            let mut args = vec![
                yes(old.is_some()),
                yes(name.is_some()),
                yes(self.animation_clock(node).is_some()),
            ];
            for s in [old.as_deref(), name, self.animation_clock(node)] {
                let bytes = s.unwrap_or_default().as_bytes();
                args.push(bytes.len() as f64);
                args.extend(bytes.iter().map(|x| *x as f64));
            }
            emit(8, &args);
        }
        fn capture_set_start_on_frame(
            &mut self,
            on: bool,
            at: f64,
        ) -> Result<Vec<u64>, EngineError> {
            self.capture_frame(Some(on), at)
        }
        fn capture_present_frame(&mut self, frame: f64) -> Result<Vec<u64>, EngineError> {
            self.capture_frame(None, frame)
        }
        fn capture_frame(
            &mut self,
            rule: Option<bool>,
            frame: f64,
        ) -> Result<Vec<u64>, EngineError> {
            let (now, shown, prior) = (self.now, self.shown, self.start_on_frame);
            let pending: Vec<_> = self
                .pending
                .iter()
                .filter_map(|key| {
                    let r = self.slots.get(key)?.running()?;
                    Some((*key, r.start, r.pending?))
                })
                .collect();
            let plays: Vec<_> = self
                .animations
                .iter()
                .map(|(&n, p)| (n, self.animating.contains(&n), p.clone()))
                .collect();
            let result = match rule {
                Some(on) => self.set_start_on_frame(on, frame),
                None => self.present_frame(frame),
            };
            emit(
                1,
                &[
                    yes(prior),
                    rule.map_or(2., yes),
                    frame,
                    now,
                    shown,
                    yes(result.is_ok()),
                    yes(self.starts_on_frame()),
                    self.now,
                    self.shown,
                    self.sample_time(),
                ],
            );
            if let Ok(nodes) = &result {
                let all = rule == Some(false) && prior;
                if rule.is_none() || all {
                    for (key, start, begin) in pending {
                        if let Some(r) = self.slots.get(&key).and_then(|s| s.running()) {
                            emit(
                                2,
                                &[
                                    yes(all),
                                    0.,
                                    0.,
                                    begin,
                                    frame,
                                    start,
                                    f64::NAN,
                                    0.,
                                    0.,
                                    if r.pending.is_some() {
                                        f64::NAN
                                    } else {
                                        r.start
                                    },
                                ],
                            );
                        }
                    }
                    for (n, active, plays) in plays {
                        if !all && !active {
                            continue;
                        }
                        let culled = self.culled.contains(&n);
                        let origin = val(self.clock_origin(n));
                        for (p, q) in plays.iter().zip(self.animation_plays(n)) {
                            let a = &p.animation;
                            emit(
                                2,
                                &[
                                    yes(all),
                                    yes(culled),
                                    yes(p.clock_wait),
                                    val(p.pending),
                                    frame,
                                    p.start,
                                    origin,
                                    a.duration,
                                    a.direction as u8 as f64,
                                    if p.pending.is_some() && q.pending.is_none() {
                                        q.start
                                    } else {
                                        f64::NAN
                                    },
                                    a.end_time(),
                                ],
                            );
                        }
                        emit(3, &[yes(nodes.contains(&n))]);
                    }
                }
            }
            result
        }
        fn capture_curve_start(&self, node: u64, p: Property) -> Option<f64> {
            let answer = self.curve_start(node, p);
            if let Some(r) = self.slots.get(&(node, p)).and_then(Slot::running) {
                emit(9, &[r.start, yes(r.pending.is_some()), val(answer)]);
            }
            answer
        }
        fn capture_exit_end(&self, node: u64, count: usize) -> Option<f64> {
            let answer = self.exit_end(node, count);
            if let Some(plays) = self.animations.get(&node) {
                let mut args = vec![count as f64, val(answer)];
                for p in plays {
                    args.extend([p.start, p.animation.end_time(), yes(p.pending.is_some())]);
                }
                emit(14, &args)
            }
            answer
        }
        fn capture_next_change(&self) -> Option<f64> {
            let now = self.sample_time();
            emit(10, &[now, yes(self.clock_pending())]);
            for key in &self.running {
                if let Some(run) = self.slots.get(key).and_then(Slot::running) {
                    let (count, duration) = match &run.curve {
                        Curve::Easing {
                            easing: crate::Easing::Steps { count, .. },
                            duration,
                        } => (*count as f64, *duration),
                        _ => (0., 0.),
                    };
                    emit(
                        11,
                        &[
                            now,
                            run.start,
                            yes(run.pending.is_some()),
                            count,
                            duration,
                            run.end_at(now),
                        ],
                    );
                }
            }
            for &node in &self.animating {
                for p in self.animation_plays(node) {
                    let a = &p.animation;
                    for prop in a.keyframes.properties() {
                        let deadline = self
                            .target(node, prop)
                            .or_else(|| base(prop))
                            .and_then(|v| a.next_change(p.local(now), prop, v, p.dark));
                        emit(
                            12,
                            &[
                                yes(self.culled.contains(&node)),
                                yes(self.lowered_for(node, prop)),
                                yes(p.hold.is_some()),
                                yes(p.pending.is_some()),
                                a.end_time(),
                                now,
                                p.start,
                                val(deadline),
                            ],
                        );
                    }
                }
            }
            let next = self.next_change();
            emit(13, &[val(next)]);
            next
        }
    }
    #[test]
    fn seeded_boundaries() {
        for (now, shown) in [(-0., 0.), (0., -0.), (-0., -0.), (0., 0.)] {
            let mut e = Engine::new();
            e.now = now;
            e.shown = shown;
            e.capture_set_start_on_frame(true, 0.).unwrap();
        }
        let mut waiting = Engine::new();
        waiting.capture_set_start_on_frame(true, 0.).unwrap();
        waiting
            .set_transitions(1, crate::Transitions::parse("opacity 1s 0.2s").unwrap())
            .unwrap();
        for x in [0., 1.] {
            waiting
                .observe(crate::Change {
                    node: 1,
                    property: Property::Opacity,
                    value: Value::scalar(x),
                    velocity: None,
                })
                .unwrap();
        }
        waiting.capture_next_change();
        waiting.capture_present_frame(0.25).unwrap();
        waiting.capture_next_change();
        let mut seed = 310877u64;
        let mut rand = || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            seed
        };
        let mut a = crate::Animation::default();
        // A negative integral number of periods has remainder -0.0.
        // With a -0.0 clock, subtracting that remainder changes the sign.
        for direction in 0..4 {
            a.direction = crate::Direction::from_wire(direction).unwrap();
            for duration in [1., 0.5, f64::from_bits(1), 1.0e-9] {
                a.duration = duration;
                for now in [0., -0.] {
                    for origin in [0., -0., 2., -2.] {
                        emit(
                            0,
                            &[
                                a.duration,
                                a.direction as u8 as f64,
                                now,
                                origin,
                                super::clock::boundary(&a, now, origin),
                            ],
                        );
                    }
                }
            }
        }
        for i in 0..640 {
            a.duration = match i % 8 {
                0 => 0.,
                1 => f64::from_bits(1),
                2 => 1.,
                3 => f64::MAX,
                _ => (rand() % 10000) as f64 / 173.,
            };
            a.direction = crate::Direction::from_wire((rand() >> 62) as u8).unwrap();
            let now = match i % 7 {
                0 => 1. - 1e-10,
                1 => 1. - 1e-8,
                _ => (rand() % 1000000) as f64 / 97.,
            };
            let origin = if i % 7 < 2 {
                0.
            } else {
                (rand() % 1000000) as f64 / 101.
            };
            emit(
                0,
                &[
                    a.duration,
                    a.direction as u8 as f64,
                    now,
                    origin,
                    super::clock::boundary(&a, now, origin),
                ],
            );
        }
    }
    #[test]
    fn seeded_clocks() {
        let mut e = Engine::new();
        for name in [
            Some("λ"),
            Some("a\0b"),
            Some("a\0b"),
            Some(""),
            None,
            Some("Å"),
        ] {
            e.capture_set_animation_clock(9, name);
        }
        let _ = e.capture_present_frame(f64::INFINITY);
        e.capture_next_change();
        let a = keyframed("blink 1s steps(3) infinite @keyframes blink{to{opacity:0}}").unwrap();
        e.capture_set_start_on_frame(true, 0.).unwrap();
        e.set_animations(9, &a).unwrap();
        e.capture_next_change();
        e.capture_present_frame(0.5).unwrap();
        e.capture_next_change();
        e.set_lowered(true);
        e.capture_next_change();
        e.capture_exit_end(9, 0);
        e.capture_exit_end(9, 20);
    }
    // CASES
}
