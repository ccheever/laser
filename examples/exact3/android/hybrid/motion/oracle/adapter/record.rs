fn record_events(&mut self, evs: Vec<GestureProgramEvent>) -> u32 {
    self.queue(0, 0, 0, &mut []);
    for event in evs {
        match event {
            GestureProgramEvent::Lifecycle { kind, .. } => {
                let op = match kind {
                    GestureEventKind::Began => 3,
                    GestureEventKind::Changed => 4,
                    GestureEventKind::Ended => 5,
                    GestureEventKind::Cancelled => 6,
                };
                self.queue(op, 0, 0, &mut []);
            }
            GestureProgramEvent::Haptic(c) => {
                let space = k::ah_event_space(self.state[0]).unwrap();
                self.state.resize(u32::try_from(space).unwrap() as usize, 0);
                assert!(k::ah_cue_post(&mut self.state, c.node, c.kind as u32).unwrap());
            }
            GestureProgramEvent::Commit(c) => {
                let node = c.node;
                let release = match c.kind {
                    exact_motion::gesture::GestureCommitKind::HeightRelease { height, .. } => {
                        Some(height)
                    }
                    _ => None,
                };
                let id = self.commits.insert(&c);
                if self.queue(if release.is_some() { 12 } else { 11 }, node, id, &mut []) == 1 {
                    self.engine.remove_property(node, Property::Height);
                    let _ = self.engine.observe(Change {
                        node,
                        property: Property::Height,
                        value: Value::new(release.unwrap(), 0.),
                        velocity: None,
                    });
                }
            }
            GestureProgramEvent::Present { .. } => {}
        }
    }
    self.queue(15, 0, 0, &mut []) as u32
}
