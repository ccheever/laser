//! Borrowed facade for K's engine transactions.
// DECLARATIONS
use laser_motion as k;
mod index {
    // INDEX
}
use index::{Set, Table};
// ROWS

fn validate(status: u32) -> Result<(), EngineError> {
    match status {
        1 => Err(EngineError::NonFinite),
        2 => Err(EngineError::InvalidValueShape),
        u32::MAX => unreachable!("invalid engine storage"),
        _ => Ok(()),
    }
}
fn validate_value(property: Property, value: Value) -> Result<(), EngineError> {
    validate(k::motion_engine_check(property as u32, &value.to_k()).unwrap())
}
fn base(p: Property) -> Option<Value> {
    let value = k::motion_engine_base(p as u32).unwrap();
    value.present.then(|| Value::scalar(value.value))
}

impl Slot {
    fn settled(target: Value) -> Self {
        Self { target, live: None }
    }
    fn presented(&self) -> Value {
        let v = self.live.as_ref().map_or(Value::ZERO, |l| l.presented);
        k::motion_engine_value(&self.target.to_k(), &v.to_k(), self.live.is_some())
            .unwrap()
            .into()
    }
    fn running(&self) -> Option<&Running> {
        self.live.as_ref()?.running.as_ref()
    }
    fn owner(&self) -> Option<Owner> {
        self.live.as_ref()?.owner
    }
    fn live(&mut self) -> &mut Live {
        self.live.get_or_insert_with(|| {
            Box::new(Live {
                presented: self.target,
                running: None,
                owner: None,
            })
        })
    }
    fn settle(&mut self) {
        if let Some(l) = &self.live {
            if !k::motion_engine_live(
                &self.target.to_k(),
                &l.presented.to_k(),
                l.running.is_some(),
                l.owner.is_some(),
            )
            .unwrap()
            {
                self.live = None;
            }
        }
    }
    fn set_target(&mut self, v: Value) {
        if !k::motion_engine_same(&self.target.to_k(), &v.to_k()).unwrap() {
            self.live();
        }
        self.target = v;
        self.settle();
    }
    fn set_presented(&mut self, v: Value) {
        if self.live.is_some() || !k::motion_engine_same(&self.target.to_k(), &v.to_k()).unwrap() {
            self.live().presented = v;
            self.settle();
        }
    }
    fn set_running(&mut self, run: Option<Running>) {
        if self.live.is_some() || run.is_some() {
            self.live().running = run;
            self.settle();
        }
    }
    fn take_running(&mut self) -> Option<Running> {
        let result = self.live.as_mut()?.running.take();
        self.settle();
        result
    }
    fn set_owner(&mut self, owner: Option<Owner>) {
        if self.live.is_some() || owner.is_some() {
            self.live().owner = owner;
            self.settle();
        }
    }
}
fn decode_run(data: &[f64], timing: &crate::TimingFunction) -> Running {
    let curve = match timing {
        crate::TimingFunction::Spring(config) => Curve::Spring {
            config: *config,
            velocity: unpack_value(&data[20..]),
            settle: data[26],
        },
        crate::TimingFunction::Easing(easing) => Curve::Easing {
            easing: easing.clone(),
            duration: data[26],
        },
    };
    Running {
        from: unpack_value(&data[5..]),
        to: unpack_value(&data[10..]),
        start: data[25],
        curve,
        reversing_adjusted_start: unpack_value(&data[15..]),
        reversing_shortening: data[27],
        pending: (!data[28].is_nan()).then_some(data[28]),
    }
}

impl Engine {
    /// Create an empty engine.
    pub fn new() -> Self {
        let mode = k::motion_engine_new().unwrap().links;
        Self::linked([&EngineLinks::ALL, &EngineLinks::SETTLE][mode as usize])
    }
    /// Current input time.
    pub fn now(&self) -> f64 {
        k::motion_engine_now(self.now).unwrap()
    }
    /// Release excess table storage.
    pub fn trim(&mut self) {
        self.slots.trim();
        self.dirty.trim();
    }
    fn declaration(&self, node: u64, p: Property) -> Option<&Transition> {
        let list = self.transitions.get(&node);
        let selectors: Vec<_> = list
            .into_iter()
            .flat_map(|t| t.0.iter().map(selector))
            .collect();
        let index = k::motion_engine_declaration(p as u32, &selectors).unwrap();
        if index == u32::MAX - 1 {
            self.layout.get(&node)
        } else {
            list?.0.get(index as usize)
        }
    }
    /// Check whether the selected property uses spring physics.
    pub fn has_spring_transition(&self, node: u64, p: Property) -> bool {
        let timing = match self.declaration(node, p).map(|t| &t.timing) {
            Some(crate::TimingFunction::Spring(_)) => 8,
            Some(crate::TimingFunction::Easing(_)) => 0,
            None => u32::MAX,
        };
        k::motion_engine_has_spring_transition(p as u32, timing).unwrap()
    }
    /// Install a node's transitions.
    pub fn set_transitions(&mut self, node: u64, t: Transitions) -> Result<(), EngineError> {
        (self.links.set_transitions)(self, node, t)
    }
    pub(super) fn set_transitions_full(
        &mut self,
        node: u64,
        t: Transitions,
    ) -> Result<(), EngineError> {
        t.validate().map_err(EngineError::Transition)?;
        let first = t.0.first().map(|t| t.parts().0).unwrap_or_default();
        if k::motion_engine_set_transitions(t.0.len() as u32, &first).unwrap() {
            self.transitions.insert(node, t);
        } else {
            self.transitions.remove(&node);
        }
        Ok(())
    }
    /// Set the separate declaration used for layout.
    pub fn set_layout_transition(&mut self, node: u64, t: &Transitions) -> Result<(), EngineError> {
        (self.links.set_layout_transition)(self, node, t)
    }
    pub(super) fn set_layout_transition_full(
        &mut self,
        node: u64,
        t: &Transitions,
    ) -> Result<(), EngineError> {
        t.validate().map_err(EngineError::Transition)?;
        let selectors: Vec<_> = t.0.iter().map(selector).collect();
        let index = k::motion_engine_set_layout_transition(&selectors).unwrap();
        if let Some(value) = t.0.get(index as usize) {
            self.layout.insert(node, value.clone());
        } else {
            self.layout.remove(&node);
        }
        Ok(())
    }
    fn keep(&mut self, key: (u64, Property), slot: Slot) {
        self.slots.insert(key, slot);
    }
    /// Check for outstanding work and retained declarations.
    pub fn at_rest(&self, node: u64) -> bool {
        let state = [
            self.transitions.get(&node).map_or(0, |t| t.0.len()) != 0,
            self.layout.contains_key(&node),
            self.node_dark.contains_key(&node),
            self.animations.contains_key(&node),
            self.animating.contains(&node),
            self.paths.contains_key(&node),
            self.timelines.names(node),
            self.clocks.names(node),
            self.running.has_node(node),
            self.pending.has_node(node),
            self.played.has_node(node),
        ];
        let flags = state
            .into_iter()
            .enumerate()
            .fold(0, |bits, (i, v)| bits | ((v as u32) << i));
        let mut lives = [0; 29];
        let mut held = self.slots.held(node);
        while held != 0 {
            let p = held.trailing_zeros();
            lives[p as usize] = self.slots[&(node, Property::from_slot(p))].live.is_some() as u8;
            held &= held - 1;
        }
        k::motion_engine_at_rest(flags, &lives).unwrap()
    }
    /// Forget all observations of a node.
    pub fn remove(&mut self, node: u64) {
        for i in 0.. {
            match k::motion_engine_remove(i).unwrap() {
                0 => break,
                1 => {
                    self.transitions.remove(&node);
                }
                2 => {
                    self.layout.remove(&node);
                }
                3 => {
                    self.node_dark.remove(&node);
                }
                4 => {
                    self.animations.remove(&node);
                }
                5 => {
                    self.animating.remove(&node);
                }
                6 => {
                    self.forced.remove(&node);
                }
                7 => {
                    self.culled.remove(&node);
                }
                8 => self.forget_timelines(node),
                9 => self.forget_clock(node),
                10 => {
                    self.paths.remove(&node);
                }
                11 => self.running.remove_node(node),
                12 => self.pending.remove_node(node),
                13 => self.played.remove_node(node),
                14 => self.slots.remove_node(node),
                _ => unreachable!(),
            }
        }
    }
    /// Release a single observed property.
    pub fn remove_property(&mut self, node: u64, p: Property) -> bool {
        let key = (node, p);
        let ops = k::motion_engine_remove_property(p as u32).unwrap();
        if ops & 32 != 0 {
            self.paths.remove(&node);
        }
        if ops & 1 != 0 {
            self.dirty.remove(&key);
        }
        if ops & 2 != 0 {
            self.running.remove(&key);
        }
        if ops & 4 != 0 {
            self.pending.remove(&key);
        }
        if ops & 8 != 0 {
            self.played.remove(&key);
        }
        ops & 16 != 0 && self.slots.remove(&key).is_some()
    }
    /// Is the property held or running?
    pub fn is_active(&self, node: u64, p: Property) -> bool {
        let s = self.slots.get(&(node, p));
        k::motion_engine_is_active(
            matches!(s.and_then(Slot::owner), Some(Owner::Held(_))),
            s.and_then(Slot::running).is_some(),
        )
        .unwrap()
    }
    /// Set the reduced motion flag.
    pub fn set_still(&mut self, b: bool) {
        self.still = k::motion_engine_set_still(b).unwrap();
    }
    /// Get the reduced motion flag.
    pub fn is_still(&self) -> bool {
        k::motion_engine_is_still(self.still).unwrap()
    }
    /// Update visibility for scheduling.
    pub fn set_visible(&mut self, node: u64, b: bool) {
        (self.links.set_visible)(self, node, b);
    }
    /// Query visibility.
    pub fn is_visible(&self, node: u64) -> bool {
        k::motion_engine_is_visible(self.culled.contains(&node)).unwrap()
    }
    /// Observe an authored change.
    pub fn observe(&mut self, c: Change) -> Result<(), EngineError> {
        (self.links.observe)(self, c, LayoutCause::Application)
    }
    /// Observe an authored or environmental change.
    pub fn observe_with_cause(&mut self, c: Change, cause: LayoutCause) -> Result<(), EngineError> {
        (self.links.observe)(self, c, cause)
    }
    pub(super) fn observe_full(
        &mut self,
        c: Change,
        cause: LayoutCause,
    ) -> Result<(), EngineError> {
        let key = (c.node, c.property);
        let mut row = EngineRow::new(self.slots.get(&key));
        let matched = self.declaration(c.node, c.property);
        let active = matched.map(|t| t.governing(c.property));
        row.change(
            c,
            cause,
            self.still,
            self.start_on_frame,
            self.transitions.contains_key(&c.node),
            matched,
            active.as_ref(),
        );
        let mut data = [0.; 30];
        let mask = k::motion_engine_observe_with_cause(
            c.property as u32,
            row.flags,
            self.sample_time(),
            &row.data,
            &row.old,
            &row.new,
            &mut data,
        )
        .unwrap();
        let result = self.apply(c, mask, &data, active.as_ref());
        self.slots.compact(&key);
        result
    }
    // Each bit is one requested storage operation from the K engine.
    fn apply(
        &mut self,
        c: Change,
        mask: u32,
        row: &[f64],
        declaration: Option<&Transition>,
    ) -> Result<(), EngineError> {
        validate(mask)?;
        let key = (c.node, c.property);
        if mask & 16384 != 0 {
            self.played.remove(&key);
        }
        if mask & 4 != 0 {
            self.keep(key, Slot::settled(c.value));
        }
        if mask & (8 | 16 | 32 | 64 | 256 | 131072) != 0 {
            let slot = self.slots.get_mut(&key).unwrap();
            if mask & 32 != 0 {
                slot.set_running(None);
            }
            if mask & 256 != 0 {
                slot.set_owner(None);
            }
            if mask & 8 != 0 {
                slot.set_target(c.value);
            }
            if mask & 64 != 0 {
                let timing = if mask & 128 != 0 {
                    match &slot.running().unwrap().curve {
                        Curve::Spring { config, .. } => crate::TimingFunction::Spring(*config),
                        Curve::Easing { easing, .. } => {
                            crate::TimingFunction::Easing(easing.clone())
                        }
                    }
                } else {
                    declaration.unwrap().timing.clone()
                };
                slot.set_running(Some(decode_run(row, &timing)));
            }
            if mask & 16 != 0 {
                slot.set_presented(unpack_value(row));
            }
        }
        if mask & 1024 != 0 {
            self.running.insert(key);
        }
        if mask & 2048 != 0 {
            self.running.remove(&key);
        }
        if mask & 4096 != 0 {
            self.pending.insert(key);
        }
        if mask & 8192 != 0 {
            self.pending.remove(&key);
        }
        if mask & 512 != 0 {
            self.dirty.insert(key);
        }
        if mask & 65536 != 0 {
            self.slots.compact(&key);
        }
        Ok(())
    }
    /// Restate an idle value without publishing a frame.
    pub fn observe_settled(&mut self, c: Change) -> Result<(), EngineError> {
        let input = EngineRow::new(self.slots.get(&(c.node, c.property)));
        let mut row = [0.; 30];
        let mask = k::motion_engine_observe_settled(
            c.property as u32,
            input.flags,
            &c.value.to_k(),
            &mut row,
        )
        .unwrap();
        if mask == 32768 {
            return self.observe(c);
        }
        self.apply(c, mask, &row, None)
    }
    /// Snap an observed property to the given value.
    pub fn snap(&mut self, node: u64, property: Property, value: Value) -> Result<(), EngineError> {
        let input = EngineRow::new(self.slots.get(&(node, property)));
        let mut row = [0.; 30];
        let mask =
            k::motion_engine_snap(property as u32, input.flags, &value.to_k(), &mut row).unwrap();
        self.apply(
            Change {
                node,
                property,
                value,
                velocity: None,
            },
            mask,
            &row,
            None,
        )
    }
    /// Advance the input clock.
    pub fn advance(&mut self, now: f64) -> Result<(), EngineError> {
        (self.links.advance)(self, now)
    }
    fn validate_time(&self, now: f64) -> Result<(), EngineError> {
        let t = k::motion_engine_settle_advance(self.now, now).unwrap();
        if t.present {
            Ok(())
        } else if t.value == 1. {
            Err(EngineError::NonFinite)
        } else {
            Err(EngineError::ClockWentBackwards)
        }
    }
    pub(super) fn advance_full(&mut self, now: f64) -> Result<(), EngineError> {
        self.validate_time(now)?;
        self.now = now;
        let t = self.sample_time();
        let keys: Vec<_> = self.running.iter().copied().collect();
        for (node, property) in keys {
            let input = EngineRow::new(self.slots.get(&(node, property)));
            let mut row = [0.; 30];
            let mask = k::motion_engine_advance(t, &input.data, &input.old, &mut row).unwrap();
            self.apply(
                Change {
                    node,
                    property,
                    value: Value::ZERO,
                    velocity: None,
                },
                mask,
                &row,
                None,
            )?;
        }
        self.retire_played(t);
        self.advance_animations();
        Ok(())
    }
    fn read(&self, node: u64, p: Property, frame: bool) -> Option<Value> {
        let slot = self.slots.get(&(node, p));
        let select = if frame {
            k::motion_engine_frame
        } else {
            k::motion_engine_sampled_value
        };
        let action = select(
            p as u32,
            slot.is_some(),
            slot.and_then(Slot::running).is_some(),
            self.lowered_for(node, p),
        )
        .unwrap();
        let value = slot.map(Slot::presented);
        match action {
            0 => None,
            1 => value,
            2 => self.animated(node, p, value.or_else(|| base(p))?).or(value),
            _ => unreachable!(),
        }
    }
    /// Drain changed values in node and property order.
    pub fn frame(&mut self) -> Vec<Presentation> {
        self.seek_timelines();
        std::mem::take(&mut self.dirty)
            .into_iter()
            .filter_map(|(node, property)| {
                self.read(node, property, true).map(|value| Presentation {
                    node,
                    property,
                    value,
                })
            })
            .collect()
    }
    /// Identify a running spring.
    pub fn spring_descriptor(&self, node: u64, p: Property) -> Option<SpringDescriptor> {
        (self.links.spring_descriptor)(self, node, p)
    }
    pub(super) fn spring_descriptor_full(
        &self,
        node: u64,
        p: Property,
    ) -> Option<SpringDescriptor> {
        let slot = self.slots.get(&(node, p));
        let kind = match slot.and_then(Slot::running).map(|r| &r.curve) {
            Some(Curve::Spring { .. }) => 8,
            Some(Curve::Easing { .. }) => 0,
            None => u32::MAX,
        };
        if !k::motion_engine_descriptor_present(kind).unwrap() {
            return None;
        }
        let row = EngineRow::new(slot);
        let d = k::motion_engine_spring_descriptor(&row.data, self.sample_time()).unwrap();
        Some(SpringDescriptor {
            start: d.start,
            from: d.origin.into(),
            target: d.target.into(),
            velocity: d.velocity.into(),
            config: crate::SpringConfig {
                stiffness: d.config.stiffness,
                damping: d.config.damping,
                mass: d.config.mass,
            },
        })
    }
    /// Lower a spring to keyframes.
    pub fn spring_frames(&self, node: u64, p: Property) -> Option<SpringFrames> {
        (self.links.spring_frames)(self, node, p)
    }
    pub(super) fn spring_frames_full(&self, node: u64, property: Property) -> Option<SpringFrames> {
        let row = EngineRow::new(self.slots.get(&(node, property)));
        let run = |dst: &mut [f64]| {
            k::motion_engine_spring_frames(&row.data, self.sample_time(), dst).unwrap()
        };
        let size = run(&mut [0.; 2]);
        if size == 0 {
            return None;
        }
        let mut dst = vec![0.; 3 + 5 * usize::try_from(-size).unwrap()];
        assert_eq!(run(&mut dst), -size);
        Some(SpringFrames {
            node,
            property,
            start: dst[0],
            duration: dst[2],
            values: dst[3..].chunks_exact(5).map(unpack_value).collect(),
        })
    }
    /// Current presentation.
    pub fn value(&self, node: u64, p: Property) -> Option<Value> {
        self.slots.get(&(node, p)).map(Slot::presented)
    }
    /// Value including the animation overlay.
    pub fn sampled_value(&self, node: u64, p: Property) -> Option<Value> {
        self.read(node, p, false)
    }
    /// Latest target.
    pub fn target(&self, node: u64, p: Property) -> Option<Value> {
        let value = self.slots.get(&(node, p))?.target;
        Some(k::motion_engine_target(&value.to_k()).unwrap().into())
    }
    /// Whether the engine can stop requesting frames.
    pub fn quiescent(&self) -> bool {
        k::motion_engine_quiescent(
            !self.running.is_empty(),
            !self.animating.is_empty(),
            self.clock_pending(),
        )
        .unwrap()
    }
    /// Whether any work changes geometry.
    pub fn spatial(&self) -> bool {
        let mask = self
            .running
            .iter()
            .fold(0, |m, (_, p)| m | (1 << (*p as u32)));
        if k::motion_engine_spatial(mask, false, false, 0., 0.).unwrap() {
            return true;
        }
        self.animating.iter().any(|node| {
            self.animations[node].iter().any(|play| {
                let properties = play
                    .animation
                    .keyframes
                    .properties()
                    .iter()
                    .fold(0, |m, p| m | (1 << (*p as u32)));
                k::motion_engine_spatial(
                    properties,
                    self.culled.contains(node),
                    play.hold.is_some(),
                    play.local(self.sample_time()),
                    play.animation.end_time(),
                )
                .unwrap()
            })
        })
    }
    /// Latest finite or infinite completion requested by any live player.
    pub fn settle_time(&self) -> Option<f64> {
        let now = self.sample_time();
        let ends: Vec<_> = self
            .running
            .iter()
            .chain(self.played.iter())
            .filter_map(|key| self.slots.get(key)?.running().map(|c| c.end_at(now)))
            .chain(self.animations_settle_time())
            .collect();
        let end = k::motion_engine_settle_time(&ends).unwrap();
        end.present.then_some(end.value)
    }
}
