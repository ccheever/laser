//! The public function table is fixed once at build time from K's routes.
// DECLARATIONS
use laser_motion as k;
impl EngineLinks {
    // TABLES
}
impl std::fmt::Debug for EngineLinks {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name)
    }
}
impl Engine {
    /// Start with the selected static dispatch table and empty stores.
    pub fn linked(links: &'static EngineLinks) -> Engine {
        let e = k::motion_engine_linked(links.mode).unwrap();
        assert_eq!(
            [
                e.pending,
                e.transitions,
                e.slots,
                e.running,
                e.played,
                e.dirty,
                e.animations,
                e.animating,
                e.lowered,
                e.forced,
                e.culled,
                e.held,
                e.layout,
                e.node_dark,
                e.timelines,
                e.clocks,
                e.paths
            ],
            [0; 17]
        );
        Engine {
            now: e.now,
            shown: e.shown,
            start_on_frame: e.start_on_frame,
            pending: Default::default(),
            transitions: Default::default(),
            slots: Default::default(),
            running: Default::default(),
            played: Default::default(),
            dirty: Default::default(),
            animations: Default::default(),
            animating: Default::default(),
            lowered: Default::default(),
            forced: Default::default(),
            culled: Default::default(),
            still: e.still,
            held: Default::default(),
            layout: Default::default(),
            dark: e.dark,
            node_dark: Default::default(),
            timelines: Default::default(),
            clocks: Default::default(),
            paths: Default::default(),
            links,
        }
    }
}
impl Default for Engine {
    fn default() -> Engine {
        match k::motion_engine_default().unwrap().links {
            0 => Engine::linked(&EngineLinks::ALL),
            1 => Engine::linked(&EngineLinks::SETTLE),
            _ => unreachable!(),
        }
    }
}
fn settle_observe(engine: &mut Engine, change: Change, _: LayoutCause) -> Answer<()> {
    let key = (change.node, change.property);
    let prior = engine.slots.get(&key);
    let action = k::motion_engine_settle_observe(
        change.property as u32,
        &change.value.to_k(),
        &change.velocity.unwrap_or(Value::ZERO).to_k(),
        &prior.map_or(Value::ZERO, |s| s.target).to_k(),
        change.velocity.is_some(),
        prior.is_some(),
    )
    .unwrap();
    match action {
        0 => return Ok(()),
        1 => return Err(EngineError::NonFinite),
        2 => return Err(EngineError::InvalidValueShape),
        3 => {
            let slot = engine.slots.get_mut(&key).unwrap();
            slot.set_target(change.value);
            slot.set_presented(change.value);
            engine.slots.compact(&key);
        }
        4 => engine.keep(key, Slot::settled(change.value)),
        _ => unreachable!(),
    }
    engine.dirty.insert(key);
    Ok(())
}
fn settle_advance(engine: &mut Engine, now: f64) -> Answer<()> {
    let update = k::motion_engine_settle_advance(engine.now, now).unwrap();
    if update.present {
        engine.now = update.value;
        return Ok(());
    }
    match update.value as u32 {
        1 => Err(EngineError::NonFinite),
        2 => Err(EngineError::ClockWentBackwards),
        _ => unreachable!(),
    }
}
