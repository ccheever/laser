use super::*;

impl ReorderSession {
    pub(super) fn string(&self, key: u64) -> String {
        let at = key as u32 as usize - 2;
        let end = at + (key >> 32) as usize;
        String::from_utf8(self.text[at..end].to_owned()).unwrap()
    }
    pub(super) fn optional(&self, key: u64) -> Option<String> {
        (key != 0).then(|| self.string(key))
    }
    pub(super) fn requests(&mut self, op: u32, args: &[u64], env: &[u64]) -> Vec<u64> {
        let mut q = vec![0; k::motion_reorder_requests(&self.words).unwrap() as usize];
        assert!(k::motion_reorder_session_apply(
            &mut self.words,
            &self.text,
            op,
            args,
            env,
            &mut q
        )
        .unwrap());
        q.truncate(self.words[6] as usize);
        q
    }
    pub(super) fn execute(&self, q: &[u64], engine: &mut Engine) -> Vec<GestureProgramEvent> {
        use GestureProgramEvent as E;
        let mut events = Vec::new();
        for r in q.chunks_exact(8) {
            let node = r[1];
            let property =
                || [Property::Translate, Property::Scale, Property::Opacity][r[2] as usize];
            let f = |i: usize| f64::from_bits(r[i]);
            let value = Value::new(f(3), f(4));
            let mut ops = match r[0] {
                5 | 10 => {
                    k::motion_reorder_seed(r[0], engine.value(node, property()).is_some()).unwrap()
                }
                tag => tag as u32,
            };
            while ops != 0 {
                match ops & 255 {
                    1 => engine.remove(node),
                    2 => {
                        let _ = engine.advance(f(3));
                    }
                    3 => {
                        let spring = SpringConfig {
                            mass: f(2),
                            stiffness: f(3),
                            damping: f(4),
                        };
                        let tr = Transition::new(
                            TransitionProperty::All,
                            0.,
                            TimingFunction::Spring(spring),
                        );
                        let _ = engine.set_transitions(node, Transitions(vec![tr]));
                    }
                    4 => {
                        let _ = engine.observe(Change {
                            node,
                            property: property(),
                            value,
                            velocity: (r[5] != 0).then(|| Value::new(f(6), f(7))),
                        });
                    }
                    6 => {
                        let _ = engine.frame();
                    }
                    7 => {
                        let _ = engine.snap(node, property(), value);
                    }
                    8 => events.push(E::Haptic(HapticCue {
                        node,
                        kind: [
                            HapticKind::ImpactMedium,
                            HapticKind::Selection,
                            HapticKind::Commit,
                        ][r[2] as usize],
                    })),
                    9 => events.push(E::Commit(GestureCommit {
                        node,
                        kind: GestureCommitKind::ReorderDrop(Box::new(ReorderDropCommit {
                            item_key: self.string(r[2]),
                            before_key: self.optional(r[3]),
                            from_list_id: self.string(r[4]),
                            to_list_id: self.string(r[5]),
                        })),
                    })),
                    _ => unreachable!(),
                }
                ops >>= 8;
            }
        }
        events
    }
    pub(super) fn run(
        &mut self,
        op: u32,
        v: &[u64],
        engine: &mut Engine,
    ) -> Vec<GestureProgramEvent> {
        let q = self.requests(op, v, &snapshot(engine));
        self.execute(&q, engine)
    }
    pub(super) fn view(&self, e: &[u64]) -> Vec<u64> {
        let mut z = vec![0; 26 + self.words[5] as usize];
        let n = k::motion_reorder_session_view(&self.words, &self.text, e, &mut z).unwrap();
        z.truncate(n as usize);
        z
    }
}
