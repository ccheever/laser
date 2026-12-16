use crate::rc_native as k;
pub(crate) struct ClipTable {
    state: [u32; 385],
    users: Vec<Users>,
}
impl Default for ClipTable {
    fn default() -> Self {
        Self {
            state: [0; 385],
            users: Vec::new(),
        }
    }
}
fn raw([x, y, width, height]: [f32; 4]) -> k::RcTile {
    k::RcTile {
        x: x.to_bits(),
        y: y.to_bits(),
        width: width.to_bits(),
        height: height.to_bits(),
    }
}
impl ClipId {
    fn raw(self) -> k::RcClipId {
        k::RcClipId {
            slot: self.slot.into(),
            owner: self.owner,
            renderer: self.renderer,
            generation: self.generation,
        }
    }
}
impl ClipTable {
    pub(crate) fn has_active_refs(&self) -> bool {
        k::rc_clip_active(&self.state).unwrap()
    }
    pub(crate) fn alloc(
        &mut self,
        rect: [f32; 4],
        producer: &'static str,
        owner: u32,
        renderer: u64,
    ) -> ClipId {
        let issued = k::rc_clip_issue(
            &mut self.state,
            k::RcRecords {
                producer: owner,
                scope: 0,
                epoch: renderer,
            },
            raw(rect),
            self.users.len() as u32,
        )
        .unwrap();
        let id = issued.id;
        let slot = id.slot;
        if slot == 0 {
            crate::refusal::clip_invalid(producer)
        }
        if slot == 65 {
            crate::refusal::clip_limit(producer, MAX_CLIPS)
        }
        self.users.resize_with(issued.extent as usize, Users::new);
        ClipId {
            slot: slot as u16,
            generation: id.generation,
            owner: id.owner,
            renderer: id.renderer,
        }
    }
    pub(crate) fn validate(&self, id: ClipId, producer: &'static str, owner: u32, renderer: u64) {
        if !k::rc_clip_valid(&self.state, &id.raw(), owner, renderer).unwrap() {
            crate::refusal::clip_invalid(producer)
        }
    }
    pub(crate) fn update(
        &mut self,
        id: ClipId,
        rect: [f32; 4],
        producer: &'static str,
        owner: u32,
        renderer: u64,
        shared: &mut KeySet<ScopeKey>,
    ) {
        if !k::rc_clip_edit(
            &mut self.state,
            k::RcRecords {
                producer: owner,
                scope: 0,
                epoch: renderer,
            },
            &id.raw(),
            false,
            false,
            raw(rect),
        )
        .unwrap()
        {
            crate::refusal::clip_invalid(producer)
        }
        shared.extend(self.users[id.slot as usize - 1].keys());
    }
    pub(crate) fn free(&mut self, id: ClipId, producer: &'static str, owner: u32, renderer: u64) {
        let at = usize::from(id.slot).wrapping_sub(1);
        let referenced = self.users.get(at).is_some_and(Users::referenced);
        if !k::rc_clip_edit(
            &mut self.state,
            k::RcRecords {
                producer: owner,
                scope: 0,
                epoch: renderer,
            },
            &id.raw(),
            true,
            referenced,
            raw([0.; 4]),
        )
        .unwrap()
        {
            crate::refusal::clip_invalid(producer)
        }
        self.users[at] = Users::new();
    }
    fn ref_change(&mut self, scope: Scope, old: u32, new: u32) {
        let sk = ScopeKey(scope);
        let held = |i: u32| {
            self.users
                .get(i.wrapping_sub(1) as usize)
                .map(|u| u.get(sk))
                .unwrap_or(0)
        };
        let (a, b) = (held(old), held(new));
        let counts = k::rc_clip_refs(&mut self.state, old, new, a, b).unwrap();
        for (i, before, next) in [(old, a, (counts >> 32) as u32), (new, b, counts as u32)] {
            if before == next {
                continue;
            }
            let map = &mut self.users[i as usize - 1];
            map.change(sk, next, false, false);
        }
    }
    fn scissor(&self, clip: u16, [x, y, width, height]: [u32; 4], scale: f32) -> Option<Rect> {
        let bounds = k::RcTile {
            x,
            y,
            width,
            height,
        };
        if clip_overflow(
            k::rc_clip_arithmetic(&self.state, clip.into(), bounds, scale.to_bits()).unwrap(),
        ) {
            return None;
        }
        let r = k::rc_scissor(
            &self.state,
            clip.into(),
            k::RcTile {
                x,
                y,
                width,
                height,
            },
            scale.to_bits(),
        )
        .unwrap();
        (r.width != 0).then_some(Rect {
            x: r.x,
            y: r.y,
            width: r.width,
            height: r.height,
        })
    }
}
