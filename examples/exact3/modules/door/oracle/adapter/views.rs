use crate::store::Store;

#[derive(Default)]
pub struct ViewCommandGate {
    k: Store,
    payloads: Vec<Json>,
    discarded: Vec<DiscardedViewCommand>,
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
            payload: self.payloads[k.get(p, 4) as usize].clone(),
            replay: match k.get(p, 5) {
                0 => ViewReplayPolicy::Once,
                1 => ViewReplayPolicy::ReplaySafe,
                2 => ViewReplayPolicy::CoalesceLatest,
                _ => unreachable!(),
            },
        }
    }
    fn discards(&mut self) -> Vec<DiscardedViewCommand> {
        let start = self.discarded.len();
        let k = &self.k;
        for i in start..k.count(43) {
            let p = k.nth(43, i);
            self.discarded.push(DiscardedViewCommand {
                command_seq: k.get(p, 0),
                target: self.incarnation(k.get(p, 1)),
                command_name: k.text(k.get(p, 3)),
                reason: match k.get(p, 2) {
                    1 => "target incarnation retired before delivery",
                    2 => "incarnation retired before mount acknowledgement",
                    3 => "plan reloaded before delivery",
                    _ => unreachable!(),
                }
                .into(),
            });
        }
        self.discarded[start..].to_vec()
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
        let token = self.k.call(
            41,
            &[
                self.target(target),
                revision,
                self.k.name(&name.into()),
                self.payloads.len() as u64,
                replay as u64,
                accepted as u64,
            ],
        );
        self.discards();
        if token == 0 {
            return None;
        }
        self.payloads.push(payload);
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
        self.discards()
    }
    pub fn on_plan_reload(&mut self) -> Vec<DiscardedViewCommand> {
        self.k.call(44, &[]);
        self.discards()
    }
    pub fn pending_len(&self) -> usize {
        self.k.call(46, &[]) as usize
    }
    pub fn discarded(&self) -> &[DiscardedViewCommand] {
        &self.discarded
    }
}
#[derive(Default)]
pub struct PublishedSnapshots {
    k: Store,
    values: Vec<Json>,
    frozen: BTreeMap<(String, String), Json>,
}
impl PublishedSnapshots {
    pub fn publish(&mut self, pkg: impl Into<String>, name: impl Into<String>, value: Json) {
        self.values.push(value);
        self.k.call(
            47,
            &[
                self.k.name(&pkg.into()),
                self.k.name(&name.into()),
                self.values.len() as u64,
            ],
        );
    }
    pub fn freeze_turn(&mut self) {
        let k = &self.k;
        k.call(48, &[]);
        self.frozen = k
            .rows(47)
            .map(|p| {
                (
                    (k.text(k.get(p, 0)), k.text(k.get(p, 1))),
                    self.values[k.get(p, 2) as usize - 1].clone(),
                )
            })
            .collect();
    }
    pub fn read(&self, pkg: &str, name: &str) -> Option<&Json> {
        let i = self.k.call(49, &[self.k.name(pkg), self.k.name(name)]);
        (i != 0).then(|| &self.values[i as usize - 1])
    }
    pub fn snapshot_map(&self) -> &BTreeMap<(String, String), Json> {
        &self.frozen
    }
}
