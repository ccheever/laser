//! Project declaration payloads and playback rows for the engine.
use super::{k, Engine, EngineError};
use crate::{Animation, Animations, Property, Value};
// DECLARATIONS

fn yes(b: bool) -> f64 {
    b as u8 as f64
}
fn mask(properties: impl IntoIterator<Item = Property>) -> u32 {
    properties.into_iter().fold(0, |m, p| m | (1 << p as u32))
}
impl AnimationPlay {
    fn row(&self) -> [f64; 6] {
        [
            self.start,
            self.hold.unwrap_or_default(),
            yes(self.hold.is_some()),
            yes(self.dark),
            self.pending.unwrap_or(f64::NAN),
            yes(self.clock_wait),
        ]
    }
    fn decode(a: &Animation, r: [f64; 6]) -> Self {
        Self {
            animation: a.clone(),
            start: r[0],
            hold: (r[2] != 0.).then_some(r[1]),
            dark: r[3] != 0.,
            pending: (!r[4].is_nan()).then_some(r[4]),
            clock_wait: r[5] != 0.,
        }
    }
    /// Time in this play's local coordinates.
    pub fn local(&self, now: f64) -> f64 {
        k::motion_animation_play_local(
            now,
            self.start,
            self.hold.unwrap_or_default(),
            self.hold.is_some(),
            self.pending.unwrap_or(f64::NAN),
        )
        .unwrap()
    }
    /// Absolute end including any wait for presentation.
    pub fn end_at(&self, now: f64) -> f64 {
        k::motion_animation_play_end_at(
            now,
            self.start,
            self.animation.end_time(),
            self.pending.unwrap_or(f64::NAN),
        )
        .unwrap()
    }
}
impl Engine {
    pub(super) fn dirty_mask(&mut self, node: u64, mask: u32) {
        let mut slots = [0; 29];
        let n = k::motion_anim_publish_properties(mask, &mut slots).unwrap();
        for &p in &slots[..n as usize] {
            self.dirty.insert((node, Property::from_slot(p)));
        }
    }
    /// Reconcile the current plays with a new declaration.
    pub fn set_animations(
        &mut self,
        node: u64,
        animations: &Animations,
    ) -> Result<(), EngineError> {
        (self.links.set_animations)(self, node, animations)
    }
    pub(super) fn set_animations_full(
        &mut self,
        node: u64,
        list: &Animations,
    ) -> Result<(), EngineError> {
        list.validate().map_err(|_| EngineError::InvalidAnimation)?;
        let now = self.sample_time();
        let bound = self.timeline_bound(node);
        let clock = self.animation_clock(node).is_some();
        let old = self.animation_plays(node);
        let mut text = vec![];
        let ends: Vec<_> = old
            .iter()
            .map(|p| {
                text.extend(p.animation.name.as_bytes());
                u32::try_from(text.len()).unwrap()
            })
            .collect();
        let mut used = vec![0; old.len()];
        let mut plays = Vec::with_capacity(list.0.len());
        let (mut started, mut resumed) = (vec![], vec![]);
        for (i, a) in list.0.iter().enumerate().rev() {
            let j = k::motion_play_match(a.name.as_bytes(), &text, &ends, &mut used).unwrap();
            assert_ne!(j, u32::MAX - 1);
            let prior = old.get(j as usize).map(AnimationPlay::row);
            let mut r = [0.; 6];
            let join = k::motion_engine_set_animations(
                now,
                self.start_on_frame,
                bound,
                clock,
                self.dark_of(node),
                a.paused,
                prior.as_ref().map_or(&[][..], |v| v.as_slice()),
                &mut r,
            )
            .unwrap();
            match join {
                1 => started.push(i),
                2 => resumed.push(i),
                0 => (),
                _ => unreachable!(),
            }
            plays.push(AnimationPlay::decode(a, r));
        }
        plays.reverse();
        let old_rows: Vec<_> = old.iter().flat_map(AnimationPlay::row).collect();
        let new_rows: Vec<_> = plays.iter().flat_map(AnimationPlay::row).collect();
        let equal: Vec<_> = old
            .iter()
            .zip(&plays)
            .map(|(o, n)| {
                let mut was = o.animation.clone();
                was.paused = n.animation.paused;
                (was == n.animation) as u8
            })
            .collect();
        if !k::motion_play_resume(now, bound, &old_rows, &new_rows, &equal).unwrap() {
            let retired = mask(old.iter().flat_map(|p| p.animation.keyframes.properties()));
            let incoming = self.play_mask(node, &plays, 2);
            self.dirty_mask(node, retired | incoming);
        }
        if plays.is_empty() {
            if !old_rows.is_empty() {
                self.animations.remove(&node);
                self.animating.remove(&node);
            }
        } else {
            self.animations.insert(node, plays);
            self.schedule_animations(node);
            self.seek_bound(node);
            self.join_clock(node, &started, &resumed);
        }
        Ok(())
    }
    pub(super) fn play_mask(&self, node: u64, plays: &[AnimationPlay], mode: u32) -> u32 {
        let now = self.sample_time();
        plays.iter().fold(0, |m, p| {
            m | k::motion_play_tick(
                mode,
                mask(p.animation.keyframes.properties()),
                self.lowered,
                self.forced.contains(&node),
                self.culled.contains(&node),
                p.hold.is_some(),
                p.pending.is_some(),
                p.local(now),
                p.animation.end_time(),
            )
            .unwrap()
        })
    }
    pub(super) fn schedule_animations(&mut self, node: u64) {
        let flags = self.play_mask(node, self.animation_plays(node), 0);
        if flags & (1 << 29) != 0 {
            self.animating.insert(node);
        } else {
            self.animating.remove(&node);
        }
    }
    pub(super) fn set_visible_full(&mut self, node: u64, visible: bool) {
        match k::motion_play_visible(self.culled.contains(&node), visible).unwrap() {
            1 => {
                self.culled.remove(&node);
                self.dirty_mask(node, self.play_mask(node, self.animation_plays(node), 1));
            }
            2 => {
                self.culled.insert(node);
            }
            _ => return,
        }
        self.schedule_animations(node);
    }
    /// Borrow the node's plays in declaration order.
    pub fn animation_plays(&self, node: u64) -> &[AnimationPlay] {
        let plays = self.animations.get(&node).map_or(&[][..], Vec::as_slice);
        let span = k::motion_engine_animation_plays(plays.len().try_into().unwrap()).unwrap();
        &plays[span.first as usize..(span.first + span.count) as usize]
    }
    /// Nodes with installed animation lists.
    pub fn animated_nodes(&self) -> impl Iterator<Item = u64> + '_ {
        let nodes = self.animations.keys();
        let span = k::motion_engine_animated_nodes(nodes.len().try_into().unwrap()).unwrap();
        nodes
            .skip(span.first as usize)
            .take(span.count as usize)
            .copied()
    }
    /// Set lowering for every property.
    pub fn set_lowered(&mut self, v: bool) {
        self.lowered = k::motion_engine_set_lowered(v).unwrap();
    }
    /// Replace the property lowering mask.
    pub fn set_lowered_properties(&mut self, properties: &[Property]) {
        let slots: Vec<_> = properties.iter().map(|p| *p as u32).collect();
        self.lowered = k::motion_engine_set_lowered_properties(&slots).unwrap();
    }
    /// Query global lowering.
    pub fn is_lowered(&self, p: Property) -> bool {
        k::motion_engine_is_lowered(self.lowered, p as u32).unwrap()
    }
    /// Query the sampling override.
    pub fn node_sampled(&self, node: u64) -> bool {
        k::motion_engine_node_sampled(self.forced.contains(&node)).unwrap()
    }
    /// Query effective lowering.
    pub fn lowered_for(&self, node: u64, p: Property) -> bool {
        k::motion_engine_lowered_for(self.lowered, p as u32, self.forced.contains(&node)).unwrap()
    }
    /// Change the sampling override.
    pub fn set_node_sampled(&mut self, node: u64, sampled: bool) {
        match k::motion_engine_set_node_sampled(self.forced.contains(&node), sampled).unwrap() {
            1 => {
                self.forced.insert(node);
            }
            2 => {
                self.forced.remove(&node);
            }
            _ => return,
        }
        self.dirty_mask(node, self.play_mask(node, self.animation_plays(node), 2));
        self.schedule_animations(node);
    }
    /// Sample the topmost applicable play.
    pub fn animated(&self, node: u64, p: Property, under: Value) -> Option<Value> {
        (self.links.animated)(self, node, p, under)
    }
    pub(super) fn animated_full(&self, node: u64, p: Property, under: Value) -> Option<Value> {
        let plays = self.animation_plays(node);
        for step in 0.. {
            let i = k::motion_engine_animated(plays.len() as u32, step).unwrap();
            let play = plays.get(i as usize)?;
            if let Some(v) =
                play.animation
                    .sample_in(play.local(self.sample_time()), p, under, play.dark)
            {
                return Some(v);
            }
        }
        unreachable!()
    }
    /// Append exit plays and report the requested end.
    pub fn play_exit(&mut self, node: u64, exit: &Animations) -> Result<f64, EngineError> {
        (self.links.play_exit)(self, node, exit)
    }
    pub(super) fn play_exit_full(
        &mut self,
        node: u64,
        exit: &Animations,
    ) -> Result<f64, EngineError> {
        exit.validate_ending()
            .map_err(|_| EngineError::InvalidAnimation)?;
        let mut row = [0.; 6];
        let end = k::motion_engine_play_exit(
            self.sample_time(),
            exit.end_time(),
            self.start_on_frame,
            self.dark_of(node),
            &mut row,
        )
        .unwrap();
        self.dirty_mask(node, mask(exit.properties()));
        self.animations
            .entry(node)
            .or_default()
            .extend(exit.0.iter().map(|a| AnimationPlay::decode(a, row)));
        self.animating.insert(node);
        Ok(end)
    }
    /// Set appearance and optionally update live plays.
    pub fn set_dark(&mut self, dark: bool, playing: bool) {
        self.dark = dark;
        for node in self.animated_nodes().collect::<Vec<_>>() {
            if k::motion_engine_set_dark(playing, self.node_dark.contains_key(&node)).unwrap() {
                self.redark(node, dark);
            }
        }
    }
    /// Override appearance on one node.
    pub fn set_node_dark(&mut self, node: u64, dark: Option<bool>, playing: bool) {
        if let Some(v) = dark {
            self.node_dark.insert(node, v);
        } else {
            self.node_dark.remove(&node);
        }
        if k::motion_engine_set_dark(playing, false).unwrap() {
            self.redark(node, self.dark_of(node));
        }
    }
    fn dark_of(&self, node: u64) -> bool {
        let value = self.node_dark.get(&node).copied();
        k::motion_engine_set_node_dark(value.is_some(), value.unwrap_or_default(), self.dark)
            .unwrap()
    }
    fn redark(&mut self, node: u64, dark: bool) {
        let mut dirty = 0;
        if let Some(plays) = self.animations.get_mut(&node) {
            for p in plays {
                let colors = mask(
                    p.animation
                        .keyframes
                        .0
                        .iter()
                        .flat_map(|f| f.dark.iter().map(|(p, _)| *p)),
                );
                dirty |= k::motion_play_appearance(p.dark, dark, colors).unwrap();
                p.dark = dark;
            }
        }
        self.dirty_mask(node, dirty);
    }
    pub(super) fn advance_animations(&mut self) {
        for node in self.animating.iter().copied().collect::<Vec<_>>() {
            let flags = self.play_mask(node, self.animation_plays(node), 0);
            self.dirty_mask(node, flags);
            if flags & (1 << 29) == 0 {
                self.animating.remove(&node);
            }
        }
    }
    pub(super) fn animations_settle_time(&self) -> Option<f64> {
        let ends: Vec<_> = self
            .animations
            .values()
            .flatten()
            .filter_map(|p| {
                let t = k::motion_play_settle(
                    self.sample_time(),
                    p.start,
                    p.animation.end_time(),
                    p.pending.unwrap_or(f64::NAN),
                    p.hold.is_some(),
                )
                .unwrap();
                t.present.then_some(t.value)
            })
            .collect();
        let t = k::motion_engine_settle_time(&ends).unwrap();
        t.present.then_some(t.value)
    }
}
