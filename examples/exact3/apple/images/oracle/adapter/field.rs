    fn field_edit_queued(&mut self, t: Target) -> bool {
        let current = self.images.producer.snapshot().header.session;
        self.pending.iter().any(|pending| {
            let (tag, node, generation, engine, known, session, kind, phase) = match pending {
                Pending::Shown(_, shown, Event::Text { .. }, ..) => {
                    (1, shown.node, shown.generation, true, true, 0, 0, 0)
                }
                Pending::Engine(Event::Text { node, .. }) => {
                    let live = self.base.engine();
                    let ok = live.is_ok();
                    let g = live.ok().and_then(|e| e.engine.node_generation(*node));
                    (2, *node, g.unwrap_or(0), ok, g.is_some(), 0, 0, 0)
                }
                Pending::Engine(Event::Shown {
                    generation, input, ..
                }) => {
                    let Event::Text { node, .. } = input.as_ref() else {
                        return false;
                    };
                    (3, *node, *generation, true, true, 0, 0, 0)
                }
                Pending::Engine(Event::Observed { record: r, .. }) => (
                    4,
                    r.node,
                    r.node_generation,
                    true,
                    true,
                    r.session,
                    r.kind,
                    r.phase,
                ),
                _ => return false,
            };
            k::aim_edit_queued(
                tag,
                t.node,
                t.generation,
                node,
                generation,
                engine,
                known,
                session,
                current,
                kind,
                phase,
            )
            .unwrap()
        }) || self.base.field_edit_queued(t)
    }
