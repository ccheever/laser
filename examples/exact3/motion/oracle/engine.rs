// Added inside the engine module only in the private observer workspace.
#[cfg(test)]
mod engine_probe {
    use super::*;
    use crate::{Animations, Keyframes};
    fn emit(bytes: &[u8]) {
        println!(
            "ENGINE {}",
            bytes.iter().map(|c| format!("{c:02x}")).collect::<String>()
        );
    }
    fn number(data: &mut Vec<u8>, x: f64) {
        data.extend(x.to_bits().to_le_bytes())
    }
    fn packed(data: &mut Vec<u8>, xs: &[f64]) {
        let mask = xs
            .iter()
            .enumerate()
            .fold(0u64, |m, (j, x)| m | (((x.to_bits() != 0) as u64) << j));
        data.extend(mask.to_le_bytes());
        for &x in xs {
            if x.to_bits() != 0 {
                number(data, x)
            }
        }
    }
    fn stamp(e: &Engine, key: (u64, Property)) -> EngineRow {
        let mut row = EngineRow::new(e.slots.get(&key));
        row.flags |= (e.running.contains(&key) as u32) << 12;
        row.flags |= (e.pending.contains(&key) as u32) << 13;
        row.flags |= (e.played.contains(&key) as u32) << 14;
        row.flags |= (e.dirty.contains(&key) as u32) << 15;
        row
    }
    fn record(
        op: u8,
        p: Property,
        now: f64,
        before: &EngineRow,
        after: &EngineRow,
        result: &Result<(), EngineError>,
    ) {
        let mut bytes = vec![
            op,
            p as u8,
            match result {
                Ok(()) => 0,
                Err(EngineError::NonFinite) => 1,
                Err(EngineError::InvalidValueShape) => 2,
                Err(EngineError::ClockWentBackwards) => 3,
                _ => unreachable!(),
            },
        ];
        bytes.extend(before.flags.to_le_bytes());
        bytes.extend(after.flags.to_le_bytes());
        number(&mut bytes, now);
        packed(&mut bytes, &before.data);
        packed(&mut bytes, &after.data);
        for x in [&before.old, &before.new, &after.old] {
            bytes.extend((x.len() as u32).to_le_bytes());
            for &v in x {
                number(&mut bytes, v)
            }
        }
        emit(&bytes)
    }
    impl Engine {
        fn captured_change(
            &mut self,
            c: Change,
            cause: LayoutCause,
            op: u8,
        ) -> Result<(), EngineError> {
            let key = (c.node, c.property);
            let mut row = stamp(self, key);
            let matching = if c.property == Property::Layout {
                self.layout.get(&c.node)
            } else {
                self.transitions
                    .get(&c.node)
                    .and_then(|t| t.matching(c.property))
            };
            let active = matching.map(|t| t.governing(c.property));
            row.change(
                c,
                cause,
                self.still,
                self.start_on_frame,
                self.transitions.contains_key(&c.node),
                matching,
                active.as_ref(),
            );
            let t = self.sample_time();
            let r = match op {
                0 => self.observe_with_cause(c, cause),
                1 => self.observe_settled(c),
                2 => self.snap(c.node, c.property, c.value),
                _ => unreachable!(),
            };
            record(op, c.property, t, &row, &stamp(self, key), &r);
            r
        }
        fn capture_observe(&mut self, c: Change) -> Result<(), EngineError> {
            self.captured_change(c, LayoutCause::Application, 0)
        }
        fn capture_observe_with_cause(
            &mut self,
            c: Change,
            cause: LayoutCause,
        ) -> Result<(), EngineError> {
            self.captured_change(c, cause, 0)
        }
        fn capture_observe_settled(&mut self, c: Change) -> Result<(), EngineError> {
            self.captured_change(c, LayoutCause::Application, 1)
        }
        fn capture_snap(
            &mut self,
            node: u64,
            property: Property,
            value: Value,
        ) -> Result<(), EngineError> {
            self.captured_change(
                Change {
                    node,
                    property,
                    value,
                    velocity: None,
                },
                LayoutCause::Application,
                2,
            )
        }
        fn capture_advance(&mut self, t: f64) -> Result<(), EngineError> {
            let old = self.now();
            let slots: Vec<_> = self
                .running
                .iter()
                .copied()
                .map(|key| (key, stamp(self, key)))
                .collect();
            let result = self.advance(t);
            let mut b = vec![
                4,
                match result {
                    Ok(()) => 0,
                    Err(EngineError::NonFinite) => 1,
                    Err(EngineError::ClockWentBackwards) => 2,
                    _ => unreachable!(),
                },
            ];
            number(&mut b, old);
            number(&mut b, t);
            number(&mut b, self.now());
            emit(&b);
            if result.is_ok() {
                for (k, prior) in slots {
                    record(3, k.1, self.sample_time(), &prior, &stamp(self, k), &result);
                }
            }
            result
        }
    }
    #[test]
    fn sequence() {
        let mut e = Engine::new();
        let c = |x| Change {
            node: 1,
            property: Property::Opacity,
            value: Value::scalar(x),
            velocity: None,
        };
        e.capture_observe_settled(c(0.)).unwrap();
        e.capture_observe_settled(c(0.5)).unwrap();
        e.capture_snap(1, Property::Opacity, Value::scalar(0.75))
            .unwrap();
        e.capture_snap(2, Property::Opacity, Value::scalar(0.25))
            .unwrap();
        e.capture_observe(c(f64::NAN)).unwrap_err();
        // Capture the pending flag before the first display callback.
        let mut waiting = Engine::new();
        waiting.set_start_on_frame(true, 0.).unwrap();
        waiting
            .set_transitions(1, Transitions::parse("opacity 1s 0.2s").unwrap())
            .unwrap();
        waiting.capture_observe(c(0.)).unwrap();
        waiting.capture_observe(c(1.)).unwrap();
        waiting.capture_advance(0.1).unwrap();
        waiting.present_frame(0.2).unwrap();
        waiting.capture_advance(0.5).unwrap();
        let mut seed = 14471u32;
        for j in 0..96 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let t = j as f64 * 0.07;
            e.capture_advance(t).unwrap();
            if j % 8 == 0 {
                let text = match j % 24 {
                    0 => "opacity 1s ease -0.2s",
                    8 => "opacity -exact-spring(150, 15, 1)",
                    _ => "opacity 0.6s linear(0, 0.7 40%, 1)",
                };
                e.set_transitions(1, Transitions::parse(text).unwrap())
                    .unwrap();
            }
            let mut change = c((seed % 5) as f64 / 4.);
            if j % 4 == 0 {
                change.velocity = Some(Value::scalar(0.1));
            }
            e.capture_observe(change).unwrap();
            if j % 11 == 0 {
                e.capture_observe_settled(c(1.)).unwrap();
            }
            if j % 19 == 0 {
                e.capture_snap(1, Property::Opacity, Value::scalar(0.5))
                    .unwrap();
            }
            e.frame();
        }
    }
    #[test]
    fn ordered_index() {
        let mut index = std::collections::BTreeSet::new();
        let mut seed = 0x533f9017u64;
        for j in 0..360 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let node = if j % 19 == 0 {
                u64::MAX
            } else {
                (seed >> 17) % 9
            };
            let p = Property::from_slot(((seed >> 23) % 29) as u32);
            let op = if j % 17 == 0 {
                3
            } else if j % 11 == 0 {
                2
            } else if j % 4 == 0 {
                1
            } else {
                0
            };
            match op {
                0 => {
                    index.insert((node, p));
                }
                1 => {
                    index.remove(&(node, p));
                }
                2 => index.retain(|(id, _)| *id != node),
                _ => index.retain(|(_, p)| *p as u32 % 3 != 1),
            }
            let mut b = vec![5, op, p as u8, index.len() as u8];
            b.extend(node.to_le_bytes());
            for &(id, k) in &index {
                b.extend(id.to_le_bytes());
                b.push(k as u8);
            }
            emit(&b)
        }
    }
    #[test]
    fn queries() {
        use crate::{Easing, SpringConfig, TimingFunction, TransitionProperty};
        for key in 0..29 {
            let p = Property::from_slot(key);
            for kind in [0u8, 1, 8] {
                let mut e = Engine::new();
                let mut bytes = vec![6, key as u8, kind];
                let t = match kind {
                    0 => Transitions::initial(),
                    1 => Transitions(vec![Transition::new(
                        TransitionProperty::All,
                        1.,
                        TimingFunction::Easing(Easing::Linear),
                    )]),
                    _ => Transitions(vec![Transition::new(
                        TransitionProperty::All,
                        0.,
                        TimingFunction::Spring(SpringConfig::default()),
                    )]),
                };
                e.set_transitions(7, t.clone()).unwrap();
                bytes.push(e.transitions.contains_key(&7) as u8);
                if p == Property::Layout {
                    e.set_layout_transition(7, &t).unwrap();
                }
                bytes.push(e.has_spring_transition(7, p) as u8);
                for x in [0., 1.] {
                    e.observe(Change {
                        node: 7,
                        property: p,
                        value: Value::scalar(x),
                        velocity: None,
                    })
                    .unwrap();
                }
                let r = e.slots.get(&(7, p)).unwrap().running();
                bytes.extend([
                    r.is_some() as u8,
                    e.is_active(7, p) as u8,
                    e.quiescent() as u8,
                    e.spatial() as u8,
                    e.at_rest(7) as u8,
                    e.spring_descriptor(7, p).is_some() as u8,
                ]);
                number(&mut bytes, r.map_or(0., |r| r.end_at(0.)));
                number(&mut bytes, e.settle_time().unwrap_or(-1.));
                bytes.push(base(p).is_some() as u8);
                number(&mut bytes, base(p).map_or(0., |v| v.x));
                emit(&bytes);
            }
        }
    }
    // CASES
}
