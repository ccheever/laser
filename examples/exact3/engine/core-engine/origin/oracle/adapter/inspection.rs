    pub(super) fn sync_geometry_frames(&mut self) {
        use exact_core::scene_delta::StringProperty;
        #[cfg(not(all(feature = "development", not(exact_core_product))))]
        let dev = false;
        #[cfg(all(feature = "development", not(exact_core_product)))]
        let dev = self.inspect.dev.is_some();
        let needed = self
            .session
            .as_ref()
            .is_some_and(|s| s.needs_geometry(self.admitted.used()));
        #[cfg(all(feature = "development", not(exact_core_product)))]
        let walked;
        let tables = match k::ce_origin_geometry(
            self.session.is_some(),
            needed,
            self.view.last.is_some(),
            dev,
        )
        .unwrap()
        {
            0 => return,
            1 => &self.view.last.as_ref().unwrap().tables,
            #[cfg(all(feature = "development", not(exact_core_product)))]
            2 => {
                let Ok(Some(current)) = self.walk() else {
                    return;
                };
                walked = current;
                &walked
            }
            _ => unreachable!(),
        };
        let session = self.session.as_mut().unwrap();
        let reader = session.reader();
        let mut rows = Vec::new();
        let mut names = Vec::new();
        for item in &tables.items {
            let n = &item.node;
            let Some(row) = reader.resolve(n.node).and_then(|id| reader.get(id)) else {
                continue;
            };
            let parent = row.layout.and_then(|l| l.parent);
            let scrolls = n.flags & exact_scene::flag::SCROLLS != 0;
            let observed = scrolls
                .then(|| session.observed_window_position(row.id))
                .flatten();
            let offset = if !scrolls {
                0.
            } else {
                observed
                    .map(|v| v.0)
                    .unwrap_or_else(|| self.view.numbers.scroll_offset(row.id))
            };
            let horizontal = scrolls
                && observed.is_none()
                && offset != 0.
                && session
                    .core()
                    .computed_style(row.id)
                    .is_some_and(|s| Self::horizontal_scroll(&s));
            rows.push(k::CeOriginBox {
                key: origin_key(row.id),
                parent: parent.map(origin_key).unwrap_or_default(),
                has_parent: parent.is_some() as u8,
                scrolls: scrolls as u8,
                observed: observed.is_some() as u8,
                horizontal: horizontal as u8,
                offset,
                x: n.x as f64,
                y: n.y as f64,
                width: n.width as f64,
                height: n.height as f64,
            });
            names.push(row.properties.owned(StringProperty::Id).ok().flatten());
        }
        assert_eq!(k::ce_sync_geometry_frames(&mut rows).unwrap(), 0);
        let mut frames = std::collections::BTreeMap::new();
        for (row, name) in rows.into_iter().zip(names) {
            if let Some(id) = name.filter(|s| !s.is_empty()) {
                frames.insert(id, [row.x, row.y, row.width, row.height]);
            }
        }
        session.set_geometry_frames(frames);
    }

    pub fn scrollable(&self) -> Vec<u32> {
        self.origin_nodes(false)
    }

    pub fn image_nodes(&self) -> Vec<u32> {
        self.origin_nodes(true)
    }

    pub fn test_identifiers(
        &self,
        since: Option<(u64, u64)>,
        mut f: impl FnMut(u32, u32, &str),
    ) -> Option<(u64, u64)> {
        let session = self.session.as_ref()?;
        let reader = session.reader();
        let state = (self.view.scene.session(), reader.epoch());
        let old = since.unwrap_or_default();
        if !k::ce_test_identifiers(true, since.is_some(), state.0, state.1, old.0, old.1).unwrap() {
            return None;
        }
        session.for_each_test_identifier(|id, name| {
            if let Some(number) = reader.number(id) {
                f(id.slot, number, name);
            }
        });
        Some(state)
    }

    pub fn field_edit_queued(&self, target: Target) -> bool {
        let live = self
            .session
            .as_ref()
            .and_then(|s| self.view.numbers.resolve(&s.reader(), target.node));
        let mut rows = [k::CeOriginEvent::default(); QUEUE_BOUND];
        for (row, item) in rows.iter_mut().zip(self.queue.iter()) {
            *row = match &item.event {
                Event::Shown {
                    generation, input, ..
                } => match input.as_ref() {
                    Event::Text { node, .. } => k::CeOriginEvent {
                        tag: 1,
                        node: *node,
                        generation: *generation,
                        kind: 0,
                    },
                    _ => continue,
                },
                Event::Text { node, .. } => k::CeOriginEvent {
                    tag: 2,
                    node: *node,
                    ..Default::default()
                },
                Event::Observed { record, .. } => k::CeOriginEvent {
                    tag: 3,
                    node: record.node,
                    generation: record.node_generation,
                    kind: record.kind,
                },
                _ => continue,
            }
        }
        k::ce_origin_pending(
            &rows[..self.queue.len()],
            target.node,
            target.generation,
            live.is_some(),
            live.map_or(0, |id| id.generation),
        )
        .unwrap()
    }

    pub fn post_observation(&mut self, input: ShownInput) -> Verdict {
        let (event, secure) = input.into_parts();
        let kind = match &event {
            Event::Observed { record, .. } => Some(record.kind),
            _ => None,
        };
        if !k::ce_post_observation(kind.is_some(), kind.unwrap_or_default()).unwrap() {
            return Verdict::AppRefused;
        }
        self.push_input(event, secure, false, None, clock_arm::PostedOrder::Arrival)
    }

    pub fn replay_journal_event(
        &mut self,
        event: Event,
        arrival: Option<Arrival>,
        admitted_observation: bool,
    ) -> Verdict {
        let from = self.next_turn_index();
        #[cfg(exact_native)]
        let (mut event, mut restore) = (event, None);
        #[cfg(not(exact_native))]
        let restore = None;
        #[cfg(exact_native)]
        if let Event::Observed { record, .. } = &mut event {
            let word = k::ce_replay_journal_event(
                true,
                true,
                admitted_observation,
                record.generation,
                self.view.scene.snapshot().header.generation,
            )
            .unwrap();
            record.generation = word as u32;
            if admitted_observation {
                restore = Some((word >> 32) as u32);
            }
        }
        #[cfg(not(exact_native))]
        let _: u64 = k::ce_replay_journal_event(false, false, admitted_observation, 0, 0).unwrap();
        let verdict = self.replay_event(event, arrival);
        if let Some(generation) = restore {
            for turn in self.turns_from_mut(from) {
                if let Cause::Event(Event::Observed { record, .. }) = &mut turn.cause {
                    record.generation = generation;
                }
            }
        }
        verdict
    }

    pub fn restore_scene_generation(&mut self, generation: u32) {
        match k::ce_restore_scene_generation(
            &mut self.view.generation,
            generation,
            cfg!(exact_native),
        )
        .unwrap()
        {
            0 => (),
            #[cfg(not(exact_native))]
            1 => self.view.scene.set_generation(generation),
            #[cfg(exact_native)]
            2 => {
                if let Ok(scene) = Scene::new(self.view.scene.session(), generation) {
                    self.view.scene = scene;
                }
            }
            _ => unreachable!(),
        }
    }

    pub fn finish_journal_replay(&mut self) -> bool {
        #[cfg(exact_native)]
        let discarded = self.view.dialogs.discard_replay();
        #[cfg(not(exact_native))]
        let discarded = false;
        if k::ce_finish_journal_replay(cfg!(exact_native), discarded, false).unwrap() == 0 {
            return false;
        }
        #[cfg(exact_native)]
        {
            let fresh = self
                .receiver
                .epoch
                .construction(self.view.scene.session())
                .stamp
                .scene_generation();
            if k::ce_finish_journal_replay(true, discarded, fresh.is_ok()).unwrap() == 2 {
                let fresh = fresh.unwrap();
                self.view.generation = fresh;
                if let Ok(scene) = Scene::new(self.view.scene.session(), fresh) {
                    self.view.scene = scene;
                }
            }
        }
        true
    }

    pub fn development_sites(&mut self, bytes: &[u8]) -> Result<(), String> {
        let encoded = self.plan().encode();
        let table = sites::DevelopmentSites::read(bytes, &encoded);
        let op = k::ce_development_sites(
            table.is_ok(),
            cfg!(all(feature = "development", not(exact_core_product))),
        )
        .unwrap();
        if op == 0 {
            return Err(table.err().unwrap());
        }
        self.inspect.sites = Some(table.unwrap());
        #[cfg(all(feature = "development", not(exact_core_product)))]
        if op == 2 {
            self.install_dev_table(bytes, &encoded)?;
        }
        Ok(())
    }

    pub fn take_posted_events(&mut self) -> Vec<Event> {
        #[cfg(exact_back_fence_active)]
        let (base, fenced) = (
            self.back_fences.0,
            core::mem::take(&mut self.back_fences.1)
                .into_iter()
                .map(|p| p.0)
                .collect::<Vec<_>>(),
        );
        #[cfg(not(exact_back_fence_active))]
        let (base, fenced) = (0, Vec::new());
        self.queue
            .drain(..)
            .enumerate()
            .filter(|(i, _)| k::ce_take_posted_events(base, *i as u32, &fenced).unwrap())
            .map(|(_, entry)| entry.event)
            .collect()
    }

    pub fn restore_posted_events(&mut self, events: Vec<Event>) {
        let count = events.len().try_into().unwrap();
        let mut input = events.into_iter();
        let mut i = 0;
        while k::ce_restore_posted_events(i, count).unwrap() {
            let _ = self.enqueue(input.next().unwrap(), false, false);
            i += 1;
        }
    }
