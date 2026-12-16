impl Awake {
    pub fn is_empty(&self) -> bool {
        ffi::gc_awake_is_empty(
            self.marked.len() as _,
            self.input.len() as _,
            self.messages.unconfirmed as _,
            self.messages.untaken as _,
            self.cues.unconfirmed as _,
            self.cues.untaken as _,
            self.tracks.len() as _,
            self.arguments as _,
        )
        .unwrap()
    }
}
use crate::tools_k::ffi;
impl Sim {
    pub fn why_awake(&self) -> Awake {
        self.whole();
        let world = &self.world;
        let work = world.store.work();
        let mut flags = [0];
        let since = ffi::gc_tools_since(
            self.tools.began.0,
            self.presented().0,
            work.fault(Fault::AwakeBeforePresent),
            work.fault(Fault::AwakeWalksWorld),
            &mut flags,
        )
        .unwrap();
        if flags[0] != 0 {
            self.hash_uncached();
        }
        let pack = |a: u32, b: u32| (u64::from(a) << 32) | u64::from(b);
        let unpack = |w: u64| ((w >> 32) as u32, w as u32);
        let entity = |w: u64| {
            let (index, generation) = unpack(w);
            Entity { index, generation }
        };
        let mut marks = Vec::new();
        let mut slots = Vec::new();
        for (slot, field) in world.schema.columns.iter().enumerate() {
            slots.push(field.name);
            for (index, _) in world.store.column_marked(slot, since) {
                let e = world.store.at(index);
                marks.push(ffi::GcToolsMark {
                    slot: slot.try_into().unwrap(),
                    live: e.is_some().into(),
                    entity: e.map_or(0, |e| pack(e.index, e.generation)),
                });
            }
        }
        for (slot, field) in world.schema.resources.iter().enumerate() {
            if world.resources.marked(slot, crate::Revision(since)) {
                marks.push(ffi::GcToolsMark {
                    slot: slots.len().try_into().unwrap(),
                    live: 0,
                    entity: 0,
                });
            }
            slots.push(field.name);
        }
        let mut keys = vec![];
        let deadlines: Vec<_> = self
            .running()
            .map(|(owner, look, ends)| {
                let (scope, key) = match owner {
                    Owner::Entity(e) => (pack(e.index, e.generation), u32::MAX),
                    Owner::Instance { scope, key } => {
                        let at = keys.len().try_into().unwrap();
                        keys.push(key);
                        (pack(scope.0, scope.1), at)
                    }
                };
                ffi::GcToolsDeadline {
                    scope,
                    key,
                    look,
                    ends: ends.0,
                }
            })
            .collect();
        let mut ids = vec![];
        let mut names = vec!["a look in no list"];
        if !deadlines.is_empty() {
            for list in world.schema.registration.lists() {
                for (id, name) in list
                    .columns
                    .iter()
                    .map(|c| (c.id, c.name))
                    .chain(list.resources.iter().map(|r| (r.id, r.name)))
                    .chain(list.looks.iter().map(|l| (l.id, l.name)))
                {
                    ids.push(id);
                    names.push(name);
                }
            }
        }
        let mut groups = vec![ffi::GcToolsGroup::default(); slots.len().min(marks.len())];
        let mut entities = vec![0; marks.len().min(groups.len().saturating_mul(8))];
        let mut tracks = vec![ffi::GcToolsRunning::default(); deadlines.len()];
        let (ticks, kinds): (Vec<_>, Vec<_>) = self
            .input
            .pending
            .queued()
            .map(|e| (e.at.0, u8::from(matches!(e.kind, InputKind::Arguments(_)))))
            .unzip();
        let confirmed = self.confirmed_through().map_or(0, |t| t.0 + 1);
        let mail = world.outbox.borrow();
        let messages: Vec<_> = mail.messages.iter().map(|m| m.tick.0).collect();
        let cues: Vec<_> = mail.cues.iter().map(|c| c.key.tick.0).collect();

        let mut at = vec![0; ticks.len()];
        let mut counts = vec![0; ticks.len()];
        let a = ffi::gc_tools_activity(
            &marks,
            work.fault(Fault::AwakeSkipsMarks),
            &deadlines,
            &ids,
            self.queued.len().try_into().unwrap(),
            &ticks,
            &kinds,
            &messages,
            &cues,
            confirmed,
            &mut groups,
            &mut entities,
            &mut tracks,
            &mut at,
            &mut counts,
        )
        .unwrap();
        assert_eq!(a.status, 0);
        Awake {
            marked: groups
                .into_iter()
                .take(a.marked as _)
                .map(|g| Marked {
                    name: slots[g.slot as usize],
                    rows: g.rows as _,
                    entities: entities[g.first as usize..(g.first + g.count) as usize]
                        .iter()
                        .copied()
                        .map(entity)
                        .collect(),
                })
                .collect(),
            input: at
                .into_iter()
                .zip(counts)
                .take(a.input as _)
                .map(|(t, n)| (Tick(t), n as _))
                .collect(),
            messages: Waiting {
                unconfirmed: a.messages_new as _,
                untaken: a.messages_ready as _,
            },
            cues: Waiting {
                unconfirmed: a.cues_new as _,
                untaken: a.cues_ready as _,
            },
            tracks: tracks
                .into_iter()
                .take(a.tracks as _)
                .map(|row| Running {
                    owner: match row.key {
                        u32::MAX => Owner::Entity(entity(row.scope)),
                        i => Owner::Instance {
                            scope: unpack(row.scope),
                            key: keys[i as usize].clone(),
                        },
                    },
                    look: names[row.name as usize],
                    ends: Tick(row.ends),
                })
                .collect(),
            arguments: a.arguments as _,
        }
    }
}
