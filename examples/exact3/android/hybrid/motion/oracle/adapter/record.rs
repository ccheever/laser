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
                let op = match c.kind {
                    HapticKind::Selection => 7,
                    HapticKind::ImpactLight => 8,
                    HapticKind::ImpactMedium => 9,
                    HapticKind::Commit => 10,
                };
                self.queue(op, c.node, 0, &mut []);
            }
            GestureProgramEvent::Commit(c) => {
                let node = c.node;
                let release = match c.kind {
                    exact_motion::gesture::GestureCommitKind::HeightRelease { height, .. } => {
                        Some(height)
                    }
                    _ => None,
                };
                let id = self.next;
                self.next += 1;
                self.loans.insert(id, c);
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
