//! Clock names and the storage projections of K's indices.
use super::{k, Engine, Set, Table};
#[derive(Debug, Default)]
pub(super) struct Clocks {
    of: Table<u64, String>,
    origins: Origins,
    joining: Table<u64, Joining>,
    held: bool,
}
#[derive(Debug, Default)]
struct Joining {
    whole: bool,
    started: Set<u64>,
    resumed: Set<u64>,
}
impl Clocks {
    pub(super) fn names(&self, node: u64) -> bool {
        self.of.contains_key(&node) || self.joining.contains_key(&node)
    }
}

// No name offsets, origin times or pending state are interpreted here.
#[derive(Debug, Default)]
struct Origins {
    text: Vec<u8>,
    words: Vec<u64>,
}
impl Origins {
    fn find(&self, name: &str) -> k::MotionClockPosition {
        let pos = k::motion_clock_find(name.as_bytes(), &self.text, &self.words).unwrap();
        assert_ne!(pos.index, u32::MAX);
        pos
    }
    fn apply(&mut self, name: &str, now: f64, action: u32) {
        loop {
            let result = k::motion_clock_apply(
                name.as_bytes(),
                now,
                action,
                &mut self.text,
                &mut self.words,
            )
            .unwrap();
            match result.code {
                1 => return,
                2 => {
                    self.text.resize(result.bytes as usize, 0);
                    self.words.resize(result.words as usize, 0);
                }
                _ => panic!("invalid or exhausted clock storage"),
            }
        }
    }
}
impl Engine {
    /// Change or clear the named animation clock.
    pub fn set_animation_clock(&mut self, node: u64, clock: Option<&str>) {
        (self.links.set_animation_clock)(self, node, clock)
    }
    pub(super) fn set_animation_clock_full(&mut self, node: u64, clock: Option<&str>) {
        let old = self.animation_clock(node);
        match k::motion_engine_set_animation_clock(
            clock.is_some(),
            old.is_some(),
            clock.unwrap_or_default().as_bytes(),
            old.unwrap_or_default().as_bytes(),
        )
        .unwrap()
        {
            0 => (),
            1 => {
                self.clocks.of.insert(node, clock.unwrap().to_owned());
                self.join_clock_node(node);
            }
            2 => self.forget_clock(node),
            _ => unreachable!(),
        }
    }
    /// Current clock name.
    pub fn animation_clock(&self, node: u64) -> Option<&str> {
        let name = self.clocks.of.get(&node).map(String::as_str);
        if k::motion_engine_animation_clock(name.is_some(), name.unwrap_or_default().as_bytes())
            .unwrap()
        {
            name
        } else {
            None
        }
    }
    /// Defer joins until the commit ends.
    pub fn hold_clock_joins(&mut self) {
        (self.links.hold_clock_joins)(self)
    }
    pub(super) fn hold_clock_joins_full(&mut self) {
        self.clocks.held = k::motion_engine_hold_clock_joins().unwrap();
    }
    /// Publish all queued joins.
    pub fn join_clocks(&mut self) {
        (self.links.join_clocks)(self)
    }
    pub(super) fn join_clocks_full(&mut self) {
        self.clocks.held = false;
        let joining = std::mem::take(&mut self.clocks.joining);
        let now = self.sample_time();
        // Repeat names are idempotent in the origin phase. No play has
        // been moved yet, and every origin update uses this same instant.
        for key in joining.keys() {
            let Some(name) = self.clocks.of.get(key) else {
                continue;
            };
            let busy = self.clocks.of.keys().any(|n| {
                if !k::motion_clock_member(
                    name.as_bytes(),
                    self.clocks.of[n].as_bytes(),
                    self.timeline_bound(*n),
                )
                .unwrap()
                {
                    return false;
                }
                self.animation_plays(*n).iter().enumerate().any(|(i, p)| {
                    let new = joining
                        .get(n)
                        .is_some_and(|j| j.whole || j.started.contains(&(i as u64)));
                    k::motion_clock_busy(
                        new,
                        p.pending.is_some(),
                        p.hold.is_some(),
                        p.local(now),
                        p.animation.end_time(),
                    )
                    .unwrap()
                })
            });
            let position = self.clocks.origins.find(name);
            let action = k::motion_engine_join_clocks(
                busy,
                position.found,
                position.value.pending,
                self.start_on_frame,
            )
            .unwrap();
            self.clocks.origins.apply(name, now, action);
        }
        for &node in joining.keys() {
            let Some(name) = self.clocks.of.get(&node) else {
                continue;
            };
            if !k::motion_clock_member(name.as_bytes(), name.as_bytes(), self.timeline_bound(node))
                .unwrap()
            {
                continue;
            }
            let position = self.clocks.origins.find(name);
            if !position.found {
                continue;
            }
            let k::MotionClockOrigin {
                origin, pending, ..
            } = position.value;
            let j = &joining[&node];
            let Some(plays) = self.animations.get_mut(&node) else {
                continue;
            };
            for (index, p) in plays.iter_mut().enumerate() {
                let index = index as u64;
                let picked = j.whole || j.started.contains(&index) || j.resumed.contains(&index);
                let a = &p.animation;
                let start = k::motion_clock_join_play(
                    picked,
                    p.hold.is_some(),
                    pending,
                    p.local(now),
                    a.end_time(),
                    a.duration,
                    a.direction as u32,
                    now,
                    origin,
                )
                .unwrap();
                if start.present {
                    p.start = start.value;
                    p.clock_wait = pending;
                    p.pending = pending.then_some(now);
                    for prop in a.keyframes.properties() {
                        self.dirty.insert((node, prop));
                    }
                }
            }
            self.schedule_animations(node);
        }
    }
    pub(super) fn join_clock(&mut self, node: u64, started: &[usize], resumed: &[usize]) {
        self.queue(node, false, started, resumed)
    }
    pub(super) fn join_clock_node(&mut self, node: u64) {
        self.queue(node, true, &[], &[])
    }
    fn queue(&mut self, node: u64, whole: bool, started: &[usize], resumed: &[usize]) {
        let c = &mut self.clocks;
        let op = k::motion_clock_queue(
            c.of.contains_key(&node),
            whole,
            c.joining.get(&node).is_some_and(|j| j.whole),
            !started.is_empty() || !resumed.is_empty(),
            c.held,
        )
        .unwrap();
        match op & 3 {
            1 => {
                let j = c.joining.entry(node).or_default();
                for &i in started {
                    j.started.insert(i as u64);
                }
                for &i in resumed {
                    j.resumed.insert(i as u64);
                }
            }
            2 => {
                c.joining.insert(
                    node,
                    Joining {
                        whole: true,
                        ..Default::default()
                    },
                );
            }
            _ => (),
        }
        if op & 4 != 0 {
            self.join_clocks();
        }
    }
    pub(super) fn clock_origin(&self, node: u64) -> Option<f64> {
        let position = self.clocks.origins.find(self.animation_clock(node)?);
        if !position.found {
            return None;
        }
        let answer = k::motion_clock_origin(
            self.timeline_bound(node),
            position.value.pending,
            position.value.origin,
        )
        .unwrap();
        answer.present.then_some(answer.value)
    }
    pub(super) fn clock_pending(&self) -> bool {
        k::motion_clock_pending(&self.clocks.origins.words).unwrap()
    }
    pub(super) fn start_clocks(&mut self, frame: f64, all: bool) {
        assert!(k::motion_clock_start(frame, all, &mut self.clocks.origins.words).unwrap());
    }
    pub(super) fn forget_clock(&mut self, node: u64) {
        self.clocks.of.remove(&node);
        self.clocks.joining.remove(&node);
    }
}
