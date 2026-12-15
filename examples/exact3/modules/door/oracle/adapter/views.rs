use crate::store::Store;
use std::cell::OnceCell;

#[derive(Clone, Debug, Default)]
pub struct ViewCommandGate {
    k: Store,

    discarded: OnceCell<Vec<DiscardedViewCommand>>,
}
impl ViewCommandGate {
    fn target(&self, t: ViewIncarnation) -> u64 {
        self.k
            .call(40, &[t.session_id, t.generation, t.view_id, t.incarnation])
    }
    fn incarnation(&self, p: u64) -> ViewIncarnation {
        let k = &self.k;
        ViewIncarnation {
            session_id: k.get(p, 0),
            generation: k.get(p, 1),
            view_id: k.get(p, 2),
            incarnation: k.get(p, 3),
        }
    }
    fn intent(&self, p: u64) -> ViewCommandIntent {
        let k = &self.k;
        ViewCommandIntent {
            command_seq: k.get(p, 0),
            target: self.incarnation(k.get(p, 1)),
            required_mount_revision: k.get(p, 2),
            command_name: k.text(k.get(p, 3)),
            payload: k.json(k.get(p, 4)),
            replay: match k.get(p, 5) {
                0 => ViewReplayPolicy::Once,
                1 => ViewReplayPolicy::ReplaySafe,
                2 => ViewReplayPolicy::CoalesceLatest,
                _ => unreachable!(),
            },
        }
    }
    fn discards(&self, tag: u64) -> Vec<DiscardedViewCommand> {
        let k = &self.k;
        k.rows(tag)
            .map(|p| DiscardedViewCommand {
                command_seq: k.get(p, 0),
                target: self.incarnation(k.get(p, 1)),
                command_name: k.text(k.get(p, 3)),
                reason: crate::reason(23 + k.get(p, 2), 0, 0, "", "", ""),
            })
            .collect()
    }
    pub fn record_on_commit(
        &mut self,
        accepted: bool,
        target: ViewIncarnation,
        revision: u64,
        name: impl Into<String>,
        payload: Json,
        replay: ViewReplayPolicy,
    ) -> Option<ViewCommandIntent> {
        if self.k.call(41, &[0, 0, 0, 0, 0, accepted as u64, 1]) == 0 {
            return None;
        }
        self.discarded.take();
        let token = self.k.call(
            41,
            &[
                self.target(target),
                revision,
                self.k.name(&name.into()),
                self.k.value(0, 0, &payload),
                replay as u64,
                accepted as u64,
            ],
        );
        if token == 0 {
            return None;
        }

        Some(self.intent(self.k.first(41, token)))
    }
    fn ready(&self, op: u32, t: ViewIncarnation, rev: u64) -> Vec<ViewCommandIntent> {
        self.k.call(op, &[self.target(t), rev]);
        self.k.rows(44).map(|p| self.intent(p)).collect()
    }
    pub fn acknowledge_mount_revision(
        &mut self,
        t: ViewIncarnation,
        rev: u64,
    ) -> Vec<ViewCommandIntent> {
        self.ready(42, t, rev)
    }
    pub fn replay_for_restore(&self, t: ViewIncarnation) -> Vec<ViewCommandIntent> {
        self.ready(45, t, 0)
    }
    pub fn retire_incarnation(&mut self, t: ViewIncarnation) -> Vec<DiscardedViewCommand> {
        self.k.call(43, &[self.target(t)]);
        self.discarded.take();
        self.discards(44)
    }
    pub fn on_plan_reload(&mut self) -> Vec<DiscardedViewCommand> {
        self.k.call(44, &[]);
        self.discarded.take();
        self.discards(44)
    }
    pub fn pending_len(&self) -> usize {
        usize::try_from(self.k.call(46, &[])).unwrap()
    }
    pub fn discarded(&self) -> &[DiscardedViewCommand] {
        self.discarded.get_or_init(|| self.discards(43))
    }
}
#[derive(Clone, Debug, Default)]
pub struct PublishedSnapshots {
    k: Store,

    frozen: OnceCell<BTreeMap<(String, String), Json>>,
}
impl PublishedSnapshots {
    pub fn publish(&mut self, pkg: impl Into<String>, name: impl Into<String>, value: Json) {
        self.k.call(
            47,
            &[
                self.k.name(&pkg.into()),
                self.k.name(&name.into()),
                self.k.write_value(0, 0, &value, true),
            ],
        );
        assert_eq!(self.k.call(136, &[]), 1);
    }
    pub fn freeze_turn(&mut self) {
        let k = &self.k;
        k.call(48, &[]);
        assert_eq!(k.call(136, &[]), 1);
        self.frozen.take();
    }
    pub fn read(&self, pkg: &str, name: &str) -> Option<&Json> {
        let k = &self.k;
        if k.call(49, &[k.name(pkg), k.name(name)]) == 0 {
            return None;
        }
        let key = (k.text(k.answer(0)), k.text(k.answer(1)));
        Some(&self.snapshot_map()[&key])
    }
    pub fn snapshot_map(&self) -> &BTreeMap<(String, String), Json> {
        self.frozen.get_or_init(|| {
            let k = &self.k;
            let map: BTreeMap<_, _> = k
                .rows(47)
                .filter(|&p| k.get(p, 2) != 0)
                .map(|p| {
                    (
                        (k.text(k.get(p, 0)), k.text(k.get(p, 1))),
                        k.json(k.get(p, 2)),
                    )
                })
                .collect();
            assert_eq!(map.len() as u64, k.call(49, &[]));
            map
        })
    }
}
impl PartialEq for PublishedSnapshots {
    fn eq(&self, other: &Self) -> bool {
        let (a, b) = (&self.k, &other.k);
        a.count(47) == b.count(47)
            && a.rows(47).all(|p| {
                let q = b.call(
                    49,
                    &[
                        b.name(&a.text(a.get(p, 0))),
                        b.name(&a.text(a.get(p, 1))),
                        1,
                    ],
                );
                q != 0
                    && [2, 3].into_iter().all(|col| {
                        let (x, y) = (a.get(p, col), b.get(q, col));
                        if x == 0 || y == 0 {
                            x == y
                        } else {
                            a.json(x) == b.json(y)
                        }
                    })
            })
    }
}
impl Eq for PublishedSnapshots {}
