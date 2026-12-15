//! The atomic operation is process-wide. K supplies both the expected
//! and desired values, including the refusal for an exhausted pair.
// DECLARATIONS
use super::{decode_run, k, unpack_value, EngineRow};
impl HoldToken {
    pub(crate) fn from_session(node: u64, property: Property, serial: u64) -> Self {
        Self {
            node,
            property,
            serial,
        }
    }
    fn pack(self) -> k::MotionHoldToken {
        k::MotionHoldToken {
            node: self.node,
            property: self.property as u32,
            serial: self.serial,
        }
    }
    /// Node that owns this hold.
    pub fn node(self) -> u64 {
        k::motion_hold_token_node(&self.pack()).unwrap()
    }
    /// Property that owns this hold.
    pub fn property(self) -> Property {
        Property::from_slot(k::motion_hold_token_property(&self.pack()).unwrap())
    }
    /// Process-wide reservation number.
    pub fn serial(self) -> u64 {
        k::motion_hold_token_serial(&self.pack()).unwrap()
    }
}
impl HoldStart {
    fn pack(self) -> k::MotionHoldStart {
        k::MotionHoldStart {
            token: self.token.pack(),
            value: self.value.to_k(),
        }
    }
    fn unpack(start: k::MotionHoldStart) -> Self {
        let t = start.token;
        Self {
            token: HoldToken {
                node: t.node,
                property: Property::from_slot(t.property),
                serial: t.serial,
            },
            value: start.value.into(),
        }
    }
}
impl TransformHold {
    pub(crate) fn from_session(translate: HoldStart, scale: HoldStart) -> Self {
        Self { translate, scale }
    }
    fn pack(self) -> k::MotionTransformHold {
        k::MotionTransformHold {
            translate: self.translate.pack(),
            scale: self.scale.pack(),
        }
    }
    /// Original translation token and captured value.
    pub fn translate(self) -> HoldStart {
        HoldStart::unpack(k::motion_transform_hold_translate(&self.pack()).unwrap())
    }
    /// Original scale token and captured value.
    pub fn scale(self) -> HoldStart {
        HoldStart::unpack(k::motion_transform_hold_scale(&self.pack()).unwrap())
    }
}
fn allocate_serial(counter: &AtomicU64) -> Result<u64, EngineError> {
    allocate_serials(counter, 1)
}
fn allocate_serials(counter: &AtomicU64, count: u64) -> Result<u64, EngineError> {
    let mut observed = counter.load(Ordering::Relaxed);
    loop {
        let r = k::motion_hold_reserve(observed, count).unwrap();
        if r.status != 0 {
            return Err(EngineError::HoldSerialExhausted);
        }
        match counter.compare_exchange_weak(
            r.expected,
            r.next,
            Ordering::Relaxed,
            Ordering::Relaxed,
        ) {
            Ok(serial) => return Ok(serial),
            Err(next) => observed = next,
        }
    }
}
fn live(status: u32) -> Result<bool, EngineError> {
    match status {
        0 => Ok(false),
        1 => Err(EngineError::NonFinite),
        2 => Err(EngineError::InvalidValueShape),
        3 => Err(EngineError::ClockWentBackwards),
        4 => Ok(true),
        _ => unreachable!(),
    }
}
impl Engine {
    fn ownership(&self, node: u64, p: Property) -> (u32, u64) {
        match self.slots.get(&(node, p)).and_then(|s| s.owner()) {
            None => (0, 0),
            Some(Owner::Held(id)) => (1, id),
            Some(Owner::Returning(id)) => (2, id),
        }
    }
    /// Is this the live token?
    pub fn has_hold(&self, t: HoldToken) -> bool {
        let (kind, id) = self.ownership(t.node, t.property);
        k::motion_engine_has_hold(kind, id, t.serial).unwrap()
    }
    /// Is this token's own return still running?
    pub fn owns_return(&self, t: HoldToken) -> bool {
        let (kind, id) = self.ownership(t.node, t.property);
        let running = self
            .slots
            .get(&(t.node, t.property))
            .and_then(|s| s.running())
            .is_some();
        k::motion_engine_owns_return(kind, id, t.serial, running).unwrap()
    }
    /// Is any live token holding this property?
    pub fn is_held(&self, node: u64, p: Property) -> bool {
        k::motion_engine_is_held(self.ownership(node, p).0).unwrap()
    }
    fn capture(&self, key: (u64, Property), input: Option<Value>, at: f64, sample: bool) -> Value {
        let slot = &self.slots[&key];
        let curve = slot.running();
        let v = if sample && input.is_none() {
            curve.map_or(Value::ZERO, |r| r.sample(at).value)
        } else {
            Value::ZERO
        };
        k::motion_hold_value(
            input.is_some(),
            sample && curve.is_some(),
            &input.unwrap_or(Value::ZERO).to_k(),
            &v.to_k(),
            &slot.presented().to_k(),
        )
        .unwrap()
        .into()
    }
    fn publish_hold(&mut self, token: HoldToken, value: Value, begin: bool) {
        let flags = k::motion_hold_writes(begin).unwrap();
        let key = (token.node, token.property);
        let slot = self.slots.get_mut(&key).unwrap();
        if flags & 16 != 0 {
            slot.set_presented(value);
        }
        if flags & 32 != 0 {
            slot.set_running(None);
        }
        if flags & 2048 != 0 {
            self.running.remove(&key);
        }
        if flags & 8192 != 0 {
            self.pending.remove(&key);
        }
        if flags & 16384 != 0 {
            self.played.remove(&key);
        }
        if flags & 524288 != 0 {
            slot.set_owner(Some(Owner::Held(token.serial)));
        }
        if flags & 512 != 0 {
            self.dirty.insert(key);
        }
    }
    /// Acquire translation and scale atomically.
    pub fn begin_transform_hold(
        &mut self,
        node: u64,
        now: f64,
        presented: Option<[Value; 2]>,
    ) -> Result<Option<TransformHold>, EngineError> {
        (self.links.begin_transform_hold)(self, node, now, presented)
    }
    pub(super) fn begin_transform_hold_full(
        &mut self,
        node: u64,
        now: f64,
        presented: Option<[Value; 2]>,
    ) -> Result<Option<TransformHold>, EngineError> {
        self.begin_transform_hold_with_counter(node, now, presented, &NEXT_SERIAL)
    }
    fn begin_transform_hold_with_counter(
        &mut self,
        node: u64,
        now: f64,
        presented: Option<[Value; 2]>,
        counter: &AtomicU64,
    ) -> Result<Option<TransformHold>, EngineError> {
        let keys = [(node, Property::Translate), (node, Property::Scale)];
        let [x, y] = keys.map(|k| self.slots.contains_key(&k));
        if !live(k::motion_hold_preflight(x, y, self.now, now).unwrap())? {
            return Ok(None);
        }
        let at = k::motion_engine_sample_time(now, self.shown).unwrap();
        let values: [Value; 2] =
            std::array::from_fn(|i| self.capture(keys[i], presented.map(|v| v[i]), at, true));
        let [a, b] = values.map(Value::to_k);
        if !live(k::motion_engine_begin_transform_hold(x, y, self.now, now, &a, &b).unwrap())? {
            return Ok(None);
        }
        let serial = allocate_serials(counter, 2)?;
        let both = k::motion_hold_pair(node, serial, &a, &b).unwrap();
        self.advance(now)?;
        let translate = HoldStart::unpack(both.translate);
        let scale = HoldStart::unpack(both.scale);
        for s in [translate, scale] {
            self.publish_hold(s.token, s.value, true);
        }
        for s in [translate, scale] {
            self.track(s.token, now, s.value);
        }
        Ok(Some(TransformHold { translate, scale }))
    }
    /// Acquire the current presentation or a supplied override.
    pub fn begin_hold(
        &mut self,
        node: u64,
        p: Property,
        now: f64,
        input: Option<Value>,
    ) -> Result<Option<HoldStart>, EngineError> {
        (self.links.begin_hold)(self, node, p, now, input)
    }
    pub(super) fn begin_hold_full(
        &mut self,
        node: u64,
        p: Property,
        now: f64,
        input: Option<Value>,
    ) -> Result<Option<HoldStart>, EngineError> {
        let key = (node, p);
        if !live(
            k::motion_engine_begin_hold(
                self.slots.contains_key(&key),
                input.is_some(),
                p as u32,
                &input.unwrap_or(Value::ZERO).to_k(),
                self.now,
                now,
            )
            .unwrap(),
        )? {
            return Ok(None);
        }
        let serial = allocate_serial(&NEXT_SERIAL)?;
        self.advance(now)?;
        let v = self.capture(key, input, self.sample_time(), self.played.contains(&key));
        let s = HoldStart::unpack(k::motion_hold_begin(node, p as u32, serial, &v.to_k()).unwrap());
        self.publish_hold(s.token, s.value, true);
        self.track(s.token, now, s.value);
        Ok(Some(s))
    }
    /// Update a live pair or refuse both changes.
    pub fn update_transform_hold(
        &mut self,
        pair: TransformHold,
        now: f64,
        v: [Value; 2],
    ) -> Result<bool, EngineError> {
        (self.links.update_transform_hold)(self, pair, now, v)
    }
    pub(super) fn update_transform_hold_full(
        &mut self,
        pair: TransformHold,
        now: f64,
        v: [Value; 2],
    ) -> Result<bool, EngineError> {
        let t = pair.translate.token;
        let s = pair.scale.token;
        if !live(
            k::motion_engine_update_transform_hold(
                self.has_hold(t),
                self.has_hold(s),
                &v[0].to_k(),
                &v[1].to_k(),
            )
            .unwrap(),
        )? {
            return Ok(false);
        }
        self.advance(now)?;
        for (token, value) in [t, s].into_iter().zip(v) {
            self.publish_hold(token, value, false);
            self.track(token, now, value);
        }
        Ok(true)
    }
    /// Update one live hold.
    pub fn update_hold(&mut self, t: HoldToken, now: f64, v: Value) -> Result<bool, EngineError> {
        (self.links.update_hold)(self, t, now, v)
    }
    pub(super) fn update_hold_full(
        &mut self,
        t: HoldToken,
        now: f64,
        v: Value,
    ) -> Result<bool, EngineError> {
        if !live(
            k::motion_engine_update_hold(self.has_hold(t), t.property as u32, &v.to_k()).unwrap(),
        )? {
            return Ok(false);
        }
        self.advance(now)?;
        self.publish_hold(t, v, false);
        self.track(t, now, v);
        Ok(true)
    }
    /// Estimate velocity over the current hold's sample history.
    pub fn hold_velocity(&self, t: HoldToken, now: f64) -> Option<Value> {
        (self.links.hold_velocity)(self, t, now)
    }
    pub(super) fn hold_velocity_full(&self, t: HoldToken, now: f64) -> Option<Value> {
        k::motion_engine_hold_velocity(self.has_hold(t), now)
            .unwrap()
            .then(|| {
                self.held
                    .get(&t.serial)
                    .map_or(Value::ZERO, |tracker| tracker.estimate(now))
            })
    }
    /// Add a displayed sample to a live hold.
    pub fn track_hold(&mut self, t: HoldToken, now: f64, v: Value) -> bool {
        (self.links.track_hold)(self, t, now, v)
    }
    pub(super) fn track_hold_full(&mut self, t: HoldToken, now: f64, v: Value) -> bool {
        let accepted = k::motion_engine_track_hold(self.has_hold(t), now, &v.to_k()).unwrap();
        if accepted {
            self.track(t, now, v);
        }
        accepted
    }
    fn track(&mut self, t: HoldToken, now: f64, v: Value) {
        if !self.held.contains_key(&t.serial) {
            let serials: Vec<_> = self
                .slots
                .entries()
                .filter_map(|s| match s.owner() {
                    Some(Owner::Held(id)) => Some(id),
                    _ => None,
                })
                .collect();
            self.held
                .retain(|id, _| k::motion_hold_retain(*id, &serials).unwrap());
        }
        self.held.entry(t.serial).or_default().push(now, v);
    }
    /// Release or cancel a hold.
    pub fn end_hold(&mut self, t: HoldToken, now: f64, end: HoldEnd) -> Result<bool, EngineError> {
        (self.links.end_hold)(self, t, now, end)
    }
    /// End with a fallback spring when no active authored declaration applies.
    pub fn end_hold_with_fallback(
        &mut self,
        t: HoldToken,
        now: f64,
        end: HoldEnd,
        fallback: Option<crate::SpringConfig>,
    ) -> Result<bool, EngineError> {
        if fallback.is_none() {
            return self.end_hold(t, now, end);
        }
        self.finish(t, now, end, fallback)
    }
    pub(super) fn end_hold_full(
        &mut self,
        t: HoldToken,
        now: f64,
        end: HoldEnd,
    ) -> Result<bool, EngineError> {
        self.finish(t, now, end, None)
    }
    fn finish(
        &mut self,
        t: HoldToken,
        now: f64,
        end: HoldEnd,
        fallback: Option<crate::SpringConfig>,
    ) -> Result<bool, EngineError> {
        let release = match end {
            HoldEnd::Release { velocity } => Some(velocity),
            HoldEnd::Cancel => None,
        };
        let v = k::motion_hold_velocity(release.is_some(), &release.unwrap_or(Value::ZERO).to_k())
            .unwrap();
        if !live(k::motion_engine_update_hold(self.has_hold(t), t.property as u32, &v).unwrap())? {
            return Ok(false);
        }
        self.advance(now)?;
        let key = (t.node, t.property);
        let active = self
            .transitions
            .get(&t.node)
            .and_then(|list| list.matching(t.property));
        let back = fallback.map(|cfg| {
            crate::Transition::new(
                crate::TransitionProperty::All,
                0.,
                TimingFunction::Spring(cfg),
            )
        });
        let choice = k::motion_engine_end_hold_with_fallback(
            self.still,
            active.is_some_and(|a| a.starts()),
            back.is_some(),
        )
        .unwrap();
        let d = [None, active, back.as_ref()][choice as usize];
        let mut row = EngineRow::new(self.slots.get(&key));
        row.change(
            crate::Change {
                node: t.node,
                property: t.property,
                value: Value::ZERO,
                velocity: Some(v.into()),
            },
            super::LayoutCause::Application,
            self.still,
            self.start_on_frame,
            false,
            None,
            d,
        );
        let mut data = [0.; 30];
        let flags = k::motion_engine_end_hold(
            d.is_some(),
            self.start_on_frame,
            now,
            self.shown,
            &row.data,
            &row.new,
            &mut data,
        )
        .unwrap();
        assert_ne!(flags, u32::MAX);
        self.held.remove(&t.serial);
        let slot = self.slots.get_mut(&key).unwrap();
        if flags & 64 != 0 {
            slot.set_running(Some(decode_run(&data, &d.unwrap().timing)));
        } else if flags & 32 != 0 {
            slot.set_running(None);
        }
        if flags & 16 != 0 {
            slot.set_presented(unpack_value(&data));
        }
        slot.set_owner((flags & 64 != 0).then_some(Owner::Returning(t.serial)));
        if flags & 1024 != 0 {
            self.running.insert(key);
        }
        if flags & 4096 != 0 {
            self.pending.insert(key);
        }
        if flags & 512 != 0 {
            self.dirty.insert(key);
        }
        Ok(true)
    }
}
