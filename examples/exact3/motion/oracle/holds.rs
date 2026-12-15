#[cfg(test)]
mod hold_probe {
    use super::*;
    use crate::transition::Curve;
    use crate::engine::{Change, LayoutCause, Slot};
    use crate::{Animations, Keyframes, Transition};
    // ROWS
    fn bit(v: bool) -> f64 {
        v as u8 as f64
    }
    fn emit(id: u8, x: &[f64]) {
        let mut raw = vec![id, x.len().try_into().unwrap()];
        for element in x {
            raw.extend(element.to_bits().to_le_bytes());
        }
        println!(
            "HOLD {}",
            raw.iter().map(|b| format!("{b:02x}")).collect::<String>()
        );
    }
    fn value(r: &mut Vec<f64>, v: Value) {
        r.extend([v.x, v.y, v.z, v.w, bit(v.oklab)]);
    }
    fn status(r: Result<bool, EngineError>) -> f64 {
        match r {
            Ok(false) => 0.,
            Err(EngineError::NonFinite) => 1.,
            Err(EngineError::InvalidValueShape) => 2.,
            Err(EngineError::ClockWentBackwards) => 3.,
            Ok(true) => 4.,
            Err(EngineError::HoldSerialExhausted) => 5.,
            _ => unreachable!(),
        }
    }
    fn bits(x: u64) -> f64 {
        f64::from_bits(x)
    }
    fn serial(before: u64, counter: &AtomicU64, count: u64, accepted: bool) {
        emit(
            0,
            &[
                bits(before),
                bits(count),
                bits(counter.load(Ordering::Relaxed)),
                bit(accepted),
            ],
        );
    }
    impl Engine {
        fn validate_token(&self, t: HoldToken) {
            let slot = self.slots.get(&(t.node, t.property));
            let (kind, id) = match slot.and_then(Slot::owner) {
                None => (0., 0),
                Some(Owner::Held(s)) => (1., s),
                Some(Owner::Returning(s)) => (2., s),
            };
            emit(
                1,
                &[
                    kind,
                    bits(id),
                    bits(t.serial),
                    bit(slot.and_then(Slot::running).is_some()),
                    bit(self.has_hold(t)),
                    bit(self.owns_return(t)),
                    bit(self.is_held(t.node, t.property)),
                ],
            );
        }
        fn capture_has_hold(&self, t: HoldToken) -> bool {
            self.validate_token(t);
            self.has_hold(t)
        }
        fn capture_owns_return(&self, t: HoldToken) -> bool {
            self.validate_token(t);
            self.owns_return(t)
        }
        fn capture_begin_hold(
            &mut self,
            node: u64,
            p: Property,
            now: f64,
            input: Option<Value>,
        ) -> Result<Option<HoldStart>, EngineError> {
            let key = (node, p);
            let slot = self.slots.get(&key);
            let at = now.max(self.shown);
            let prior = self.now;
            let mut args = vec![
                bit(slot.is_some()),
                bit(input.is_some()),
                p as u8 as f64,
                prior,
                now,
            ];
            value(&mut args, input.unwrap_or(Value::ZERO));
            let sample = slot
                .and_then(Slot::running)
                .filter(|_| now.is_finite())
                .map(|r| r.sample(at));
            let on_host = self.played.contains(&key);
            let presented = slot.map(Slot::presented).unwrap_or(Value::ZERO);
            let target = slot.map(|s| s.target).unwrap_or(Value::ZERO);
            let before = NEXT_SERIAL.load(Ordering::Relaxed);
            let result = self.begin_hold(node, p, now, input);
            let code = status(result.clone().map(|r| r.is_some()));
            args.extend([
                code,
                self.now,
                bits(before),
                bits(node),
                bit(on_host),
                bit(sample.is_some()),
                bit(sample.as_ref().is_some_and(|s| s.done)),
            ]);
            value(&mut args, sample.map_or(presented, |s| s.value));
            value(&mut args, presented);
            value(&mut args, target);
            if let Ok(Some(s)) = &result {
                serial(before, &NEXT_SERIAL, 1, true);
                self.validate_token(s.token);
                value(&mut args, s.value);
                args.extend([
                    bits(s.token.serial),
                    bits(s.token.node),
                    s.token.property as u8 as f64,
                ]);
            }
            emit(2, &args);
            result
        }
        fn capture_begin_transform_hold(
            &mut self,
            node: u64,
            now: f64,
            input: Option<[Value; 2]>,
        ) -> Result<Option<TransformHold>, EngineError> {
            self.capture_begin_transform_hold_with_counter(node, now, input, &NEXT_SERIAL)
        }
        fn capture_begin_transform_hold_with_counter(
            &mut self,
            node: u64,
            now: f64,
            input: Option<[Value; 2]>,
            counter: &AtomicU64,
        ) -> Result<Option<TransformHold>, EngineError> {
            let keys = [(node, Property::Translate), (node, Property::Scale)];
            let mut args = vec![
                bit(self.slots.contains_key(&keys[0])),
                bit(self.slots.contains_key(&keys[1])),
                self.now,
                now,
            ];
            for (i, k) in keys.into_iter().enumerate() {
                let slot = self.slots.get(&k);
                let shown = slot.map(Slot::presented).unwrap_or(Value::ZERO);
                let sample = slot
                    .and_then(Slot::running)
                    .filter(|_| now.is_finite())
                    .map(|r| r.sample(now.max(self.shown)).value);
                value(
                    &mut args,
                    input.map_or_else(|| sample.unwrap_or(shown), |v| v[i]),
                );
            }
            let before = counter.load(Ordering::Relaxed);
            let result = self.begin_transform_hold_with_counter(node, now, input, counter);
            let code = status(result.clone().map(|r| r.is_some()));
            args.extend([
                code,
                self.now,
                bits(node),
                bits(before),
                bits(counter.load(Ordering::Relaxed)),
            ]);
            if code == 4. || code == 5. {
                serial(before, counter, 2, code == 4.);
            }
            if let Ok(Some(pair)) = &result {
                for s in [pair.translate(), pair.scale()] {
                    self.validate_token(s.token);
                    value(&mut args, s.value);
                    args.extend([
                        bits(s.token.node),
                        s.token.property as u8 as f64,
                        bits(s.token.serial),
                    ]);
                }
            }
            emit(3, &args);
            result
        }
        fn capture_update_hold(
            &mut self,
            t: HoldToken,
            now: f64,
            v: Value,
        ) -> Result<bool, EngineError> {
            self.validate_token(t);
            let mut args = vec![
                bit(self.has_hold(t)),
                t.property as u8 as f64,
                self.now,
                now,
            ];
            value(&mut args, v);
            let r = self.update_hold(t, now, v);
            args.extend([
                status(r.clone()),
                self.now,
                bit(self.value(t.node, t.property) == Some(v)),
            ]);
            emit(4, &args);
            r
        }
        fn capture_update_transform_hold(
            &mut self,
            pair: TransformHold,
            now: f64,
            v: [Value; 2],
        ) -> Result<bool, EngineError> {
            let mut args = vec![
                bit(self.has_hold(pair.translate.token)),
                bit(self.has_hold(pair.scale.token)),
                self.now,
                now,
            ];
            for x in v {
                value(&mut args, x);
            }
            let r = self.update_transform_hold(pair, now, v);
            args.extend([status(r.clone()), self.now]);
            for (i, start) in [pair.translate, pair.scale].iter().enumerate() {
                args.push(bit(
                    self.value(start.token.node, start.token.property) == Some(v[i])
                ));
            }
            emit(5, &args);
            r
        }
        fn capture_track_hold(&mut self, t: HoldToken, now: f64, v: Value) -> bool {
            let mut args = vec![bit(self.has_hold(t)), now];
            value(&mut args, v);
            let r = self.track_hold(t, now, v);
            args.push(bit(r));
            emit(6, &args);
            r
        }
        fn capture_hold_velocity(&self, t: HoldToken, now: f64) -> Option<Value> {
            let r = self.hold_velocity(t, now);
            emit(7, &[bit(self.has_hold(t)), now, bit(r.is_some())]);
            r
        }
        fn capture_end_hold(
            &mut self,
            t: HoldToken,
            now: f64,
            end: HoldEnd,
        ) -> Result<bool, EngineError> {
            self.capture_end_hold_with_fallback(t, now, end, None)
        }
        fn capture_end_hold_with_fallback(
            &mut self,
            t: HoldToken,
            now: f64,
            end: HoldEnd,
            fallback: Option<crate::SpringConfig>,
        ) -> Result<bool, EngineError> {
            let key = (t.node, t.property);
            let mut row = EngineRow::new(self.slots.get(&key));
            let matched = self
                .transitions
                .get(&t.node)
                .and_then(|list| list.matching(t.property));
            let spring = fallback.map(|cfg| {
                Transition::new(
                    crate::TransitionProperty::All,
                    0.,
                    TimingFunction::Spring(cfg),
                )
            });
            let velocity = match end {
                HoldEnd::Release { velocity } => Some(velocity),
                HoldEnd::Cancel => None,
            };
            let active = matched.filter(|d| d.starts()).or(spring.as_ref());
            row.change(
                Change {
                    node: t.node,
                    property: t.property,
                    value: Value::ZERO,
                    velocity,
                },
                LayoutCause::Application,
                self.still,
                self.start_on_frame,
                false,
                matched,
                active,
            );
            let mut args = vec![
                bit(self.has_hold(t)),
                t.property as u8 as f64,
                self.now,
                now,
                self.shown,
                bit(self.still),
                bit(matched.is_some_and(|d| d.starts())),
                bit(fallback.is_some()),
                bit(self.start_on_frame),
                bit(velocity.is_some()),
            ];
            let r = self.end_hold_with_fallback(t, now, end, fallback);
            args.extend([
                status(r.clone()),
                self.now,
                bit(self.owns_return(t)),
                bit(self.running.contains(&key)),
                bit(self.pending.contains(&key)),
                bit(self.dirty.contains(&key)),
                bit(self.held.contains_key(&t.serial)),
            ]);
            args.extend(row.data);
            let after = EngineRow::new(self.slots.get(&key));
            args.extend(&after.data[5..10]);
            args.extend(&after.data[20..45]);
            args.extend(row.new);
            emit(8, &args);
            self.validate_token(t);
            r
        }
    }
    #[test]
    fn fallback_and_velocity() {
        let mut seed = 37u64;
        for i in 0..48 {
            let mut e = Engine::new();
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let p = Property::Translate;
            e.observe(Change {
                node: seed,
                property: p,
                value: Value::ZERO,
                velocity: None,
            })
            .unwrap();
            let t = e
                .capture_begin_hold(seed, p, 0., Some(Value::new(3., 2.)))
                .unwrap()
                .unwrap()
                .token;
            e.set_start_on_frame(i % 3 == 0, 0.).unwrap();
            e.set_still(i % 7 == 0);
            e.capture_track_hold(t, f64::NAN, Value::ZERO);
            e.capture_hold_velocity(t, 0.125);
            let end = if i % 2 == 0 {
                HoldEnd::Cancel
            } else {
                HoldEnd::Release {
                    velocity: Value::new((seed % 97) as f64, 0.),
                }
            };
            e.capture_end_hold_with_fallback(
                t,
                0.25,
                end,
                Some(crate::SpringConfig {
                    mass: 1.,
                    stiffness: 150.,
                    damping: 10.,
                }),
            )
            .unwrap();
            e.capture_hold_velocity(t, 0.25);
        }
        for start in [1, u64::MAX - 2, u64::MAX - 1, u64::MAX] {
            for n in [1, 2] {
                let counter = AtomicU64::new(start);
                let result = allocate_serials(&counter, n);
                serial(start, &counter, n, result.is_ok());
            }
        }
    }
    // CASES
}
