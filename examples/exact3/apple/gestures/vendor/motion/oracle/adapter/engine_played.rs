//! Project K handoff and retirement operations into the borrowed engine.
// DECLARATIONS
impl Engine {
    /// Is the transition currently played by the host?
    pub fn is_played(&self, node: u64, property: Property) -> bool {
        k::motion_engine_is_played(self.played.contains(&(node, property))).unwrap()
    }
    /// Transitions sampled by the engine.
    pub fn running_transitions(&self) -> impl Iterator<Item = (u64, Property)> + '_ {
        let span =
            k::motion_engine_running_transitions(self.running.len().try_into().unwrap()).unwrap();
        self.running
            .iter()
            .skip(span.first as usize)
            .take(span.count as usize)
            .copied()
    }
    /// Transitions given to an external player.
    pub fn played_transitions(&self) -> impl Iterator<Item = (u64, Property)> + '_ {
        let span =
            k::motion_engine_played_transitions(self.played.len().try_into().unwrap()).unwrap();
        self.played
            .iter()
            .skip(span.first as usize)
            .take(span.count as usize)
            .copied()
    }
    fn reclaim(&mut self, node: u64, property: Property, restore: bool) -> bool {
        let key = (node, property);
        let at = self.sample_time();
        let played = self.played.contains(&key);
        let sample = self
            .slots
            .get(&key)
            .and_then(Slot::running)
            .map(|r| r.sample(at));
        let decide = if restore {
            k::motion_engine_reclaim_transition
        } else {
            k::motion_engine_reclaim_played
        };
        let flags = decide(
            played,
            sample.is_some(),
            sample.as_ref().is_some_and(|s| s.done),
        )
        .unwrap();
        if flags & 16384 != 0 {
            self.played.remove(&key);
        }
        if flags & 48 != 0 {
            let slot = self.slots.get_mut(&key).unwrap();
            if flags & 32 != 0 {
                slot.set_running(None);
            }
            if flags & 16 != 0 {
                let value = if flags & 32 != 0 {
                    slot.target
                } else {
                    sample.unwrap().value
                };
                slot.set_presented(value);
            }
        }
        if flags & 1024 != 0 {
            self.running.insert(key);
        }
        if flags & 512 != 0 {
            self.dirty.insert(key);
        }
        flags != 0
    }
    /// Reclaim and restore the target if this transition has finished.
    pub fn reclaim_transition(&mut self, node: u64, p: Property) -> bool {
        self.reclaim(node, p, true)
    }
    /// Return ownership of a played transition to the engine.
    pub fn reclaim_played(&mut self, node: u64, p: Property) -> bool {
        self.reclaim(node, p, false)
    }
    fn ends(&self, node: u64, p: Property) -> Option<k::MotionTransitionEnds> {
        let slot = self.slots.get(&(node, p))?;
        slot.running()?;
        let row = EngineRow::new(Some(slot));
        Some(k::motion_engine_transition_ends(&row.data, self.sample_time()).unwrap())
    }
    /// Endpoints and timing information before handoff.
    pub fn transition_ends(&self, node: u64, p: Property) -> Option<TransitionEnds> {
        let e = self.ends(node, p)?;
        Some(TransitionEnds {
            from: e.origin.into(),
            to: e.to.into(),
            start: e.start,
            waits: e.waits,
        })
    }
    /// Copy a transition and its wait flag.
    pub fn transition(&self, node: u64, p: Property) -> Option<(PlayedTransition, bool)> {
        let run = self.slots.get(&(node, p))?.running()?;
        let ends = self.ends(node, p)?;
        let info =
            k::motion_engine_transition(&ends, matches!(&run.curve, Curve::Spring { .. })).unwrap();
        Some((
            PlayedTransition {
                from: info.origin.into(),
                to: info.to.into(),
                start: info.start,
                curve: played_curve(run, info.curve)?,
            },
            ends.waits,
        ))
    }
    /// Transfer a transition to a player.
    pub fn play_transition(&mut self, node: u64, p: Property) -> Option<PlayedTransition> {
        (self.links.play_transition)(self, node, p)
    }
    pub(super) fn play_transition_full(
        &mut self,
        node: u64,
        p: Property,
    ) -> Option<PlayedTransition> {
        let key = (node, p);
        let slot = self.slots.get(&key)?;
        let preview = self.transition(node, p);
        let mask = k::motion_engine_play_transition(
            slot.owner().is_some(),
            slot.running().is_some(),
            preview.is_some(),
        )
        .unwrap();
        if mask == 0 {
            return None;
        }
        let (played, _) = preview?;
        let slot = self.slots.get_mut(&key)?;
        if mask & 16 != 0 {
            slot.set_presented(slot.target);
        }
        if mask & 8192 != 0 {
            let run = slot.live.as_mut()?.running.as_mut()?;
            run.start = played.start;
            run.pending = None;
            self.pending.remove(&key);
        }
        if mask & 2048 != 0 {
            self.running.remove(&key);
        }
        if mask & 262144 != 0 {
            self.played.insert(key);
        }
        if mask & 512 != 0 {
            self.dirty.insert(key);
        }
        Some(played)
    }
    /// Endpoints and curve for a handed-off path.
    pub fn played_path(
        &self,
        node: u64,
    ) -> Option<(Arc<PathValue>, Arc<PathValue>, f64, PlayedCurve)> {
        let key = (node, Property::D);
        let run = self.slots.get(&key).and_then(Slot::running);
        let track = self.paths.get(&node);
        if !k::motion_engine_played_path(self.played.contains(&key), run.is_some(), track.is_some())
            .unwrap()
        {
            return None;
        }
        Some((
            track?.from.clone(),
            track?.target.clone(),
            run?.start,
            self.transition(node, Property::D)?.0.curve,
        ))
    }
    pub(super) fn retire_played(&mut self, now: f64) {
        let (slots, dirty) = (&mut self.slots, &mut self.dirty);
        self.played.retain(|key| {
            let slot = slots.get_mut(key);
            let run = slot.as_deref().and_then(Slot::running);
            let flags = k::motion_play_retire(
                slot.is_some(),
                run.is_some(),
                run.is_some_and(|r| r.sample(now).done),
            )
            .unwrap();
            if flags & 32 != 0 {
                slot.unwrap().set_running(None);
            }
            if flags & 512 != 0 {
                dirty.insert(*key);
            }
            flags & 16384 == 0
        });
    }
}
fn played_curve(r: &Running, kind: u32) -> Option<PlayedCurve> {
    match (kind, &r.curve) {
        (0, Curve::Easing { easing, duration }) => Some(PlayedCurve::Easing {
            easing: easing.clone(),
            duration: *duration,
        }),
        (1, _) => {
            let (duration, values) = r.spring_frames()?;
            Some(PlayedCurve::Frames { duration, values })
        }
        _ => unreachable!(),
    }
}
