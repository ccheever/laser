    pub fn open_terminal(
        plan: Plan,
        id: u64,
        platform: Box<dyn exact_scene::text::StyledPlatform>,
        viewport: Viewport,
        links: Links,
    ) -> Result<Self, String> {
        let column = match k::ce_open_terminal().unwrap() {
            5 => exact_core_plan::StyleColumn::Terminal,
            _ => unreachable!(),
        };
        Self::product(
            plan,
            id,
            HostInputs {
                viewport,
                platform,
                column,
            },
            links,
        )
    }

    pub fn open_modals(&self) -> Vec<String> {
        let rows = self.session.as_ref().and_then(|s| s.open_modals());
        if k::ce_open_modals(&self.shell, rows.is_some()).unwrap() {
            rows.unwrap().to_vec()
        } else {
            Vec::new()
        }
    }

    pub fn update_terminal_surface(
        &mut self,
        sample: TerminalSurfaceSample,
    ) -> Result<bool, String> {
        let mut step = 0;
        let mut input = Some(sample);
        let mut result = Ok(false);
        loop {
            step = k::ce_update_terminal_surface(
                step,
                &self.shell,
                result.is_ok(),
                matches!(result, Ok(true)),
            )
            .unwrap();
            match step {
                1 => {
                    result = self
                        .session
                        .as_mut()
                        .unwrap()
                        .update_terminal_surface(input.take().unwrap())
                }
                2 => return Ok(false),
                3 => {
                    return Err(format!(
                        "terminal surface update failed: {:?}",
                        result.unwrap_err()
                    ))
                }
                4 => {
                    self.view.status.changed(false);
                    return Ok(true);
                }
                _ => unreachable!(),
            }
        }
    }

    pub fn take_revision_with_terminal(
        &mut self,
        previous: Option<&TerminalCompanion>,
    ) -> Result<Option<(Revision, TerminalCompanion)>, String> {
        #[cfg(not(exact_native))]
        let ready = self
            .session
            .as_ref()
            .is_some_and(|s| self.view.status.ready(s.core()));
        #[cfg(exact_native)]
        let ready = false;
        let mut step = 0;
        let mut changed = false;
        let mut result = Ok(None);
        loop {
            step = k::ce_take_revision_with_terminal(
                &self.shell,
                step,
                cfg!(exact_native),
                ready,
                previous.is_some(),
                result.is_ok(),
                matches!(result, Ok(Some(_))),
                changed,
            )
            .unwrap();
            match step {
                1 => result = self.take_revision(),
                #[cfg(not(exact_native))]
                2 => changed = self.has_terminal_metadata_change(previous.unwrap()),
                #[cfg(not(exact_native))]
                3 => {
                    let roots = self
                        .view
                        .last
                        .as_ref()
                        .map(|p| p.tables.roots.clone())
                        .unwrap_or_default();
                    result = self.view.scene.empty_delta(&roots).map(Some);
                }
                #[cfg(not(exact_native))]
                4 => {
                    let revision = result.as_ref().unwrap().as_ref().unwrap().header.revision;
                    if let Err(e) = self
                        .session
                        .as_mut()
                        .unwrap()
                        .taken(&mut self.view.status, Some(revision))
                    {
                        result = Err(format!("freeze published core epoch: {e:?}"));
                    }
                }
                5 => {
                    let revision = result.unwrap().unwrap();
                    let companion = self.extract_terminal_companion(revision.header.revision);
                    return Ok(Some((revision, companion)));
                }
                6 => return Ok(None),
                7 => return Err(result.err().unwrap()),
                _ => unreachable!(),
            }
        }
    }

    fn has_terminal_metadata_change(&self, previous: &TerminalCompanion) -> bool {
        if !k::ce_origin_reader(&self.shell, true).unwrap() {
            return false;
        }
        let session = self.session.as_ref().unwrap();
        let reader = session.style_reader();
        let Some(updates) = reader
            .pending_updates()
            .or_else(|| reader.pending_change().map(|c| c.updated))
        else {
            return false;
        };
        let prior: Vec<_> = previous
            .nodes
            .iter()
            .map(|(&number, m)| k::CeOriginPrior {
                number,
                opacity: m.opacity.to_bits(),
                negative: m.negative_tab_index as u8,
            })
            .collect();
        for row in &updates {
            let held = self.view.numbers.held(row.id);
            let record = k::ce_origin_prior(
                &prior,
                held.is_some(),
                held.unwrap_or_default(),
                negative_tab_index(row),
            )
            .unwrap();
            match record as u32 {
                0 => continue,
                2 => return true,
                _ => (),
            }
            let Some((_, site)) = self.view.sites.site(session.core(), row.id) else {
                continue;
            };
            let frame = reader.host_frame(row);
            let paint = reader
                .paint(site.declaration, row, [frame[2], frame[3]])
                .and_then(|p| p.opacity);
            let style = reader.computed_style(row.id).map(|s| s.opacity());
            let next = k::ce_origin_opacity(
                paint.is_some(),
                paint.unwrap_or_default().to_bits(),
                style.is_some(),
                style.unwrap_or_default().to_bits(),
            )
            .unwrap();
            if k::ce_origin_metadata_change(
                true,
                true,
                false,
                false,
                true,
                next,
                (record >> 32) as u32,
            )
            .unwrap()
            {
                return true;
            }
        }
        false
    }

    fn extract_terminal_companion(&self, revision: u64) -> TerminalCompanion {
        let mut raw_rows = Vec::new();
        let mut fields = Vec::new();
        let mut bytes = Vec::new();
        let open_modals = self.open_modals();
        if k::ce_origin_reader(&self.shell, self.view.last.is_some()).unwrap() {
            let session = self.session.as_ref().unwrap();
            let projection = self.view.last.as_ref().unwrap();
            let reader = session.style_reader();
            let raw = session.reader();
            for item in &projection.tables.items {
                let node = &item.node;
                let Some(slot) = self.view.numbers.resolve(&raw, node.node) else {
                    continue;
                };
                let Some(row) = raw.get(slot) else {
                    continue;
                };
                let site = self
                    .view
                    .sites
                    .site(session.core(), slot)
                    .map(|entry| entry.1);
                let string = |property| row.properties.owned(property).ok().flatten();
                let keyword = |value: Option<&str>| {
                    k::ce_origin_keyword(value.unwrap_or_default().as_bytes()).unwrap()
                };
                let control = site.and_then(|s| self.view.sites.control(s));
                let declaration = site
                    .map(|s| s.declaration)
                    .filter(|&d| d != exact_core_plan::lists::VIEW);
                let mut press = false;
                let mut key = false;
                if let Some(d) = declaration {
                    for h in self.plan.node(exact_plan::NodesId(d)).handlers.iter() {
                        match self.plan.handler(h).event {
                            exact_plan::EventKind::Press => press = true,
                            exact_plan::EventKind::Key => key = true,
                            _ => (),
                        }
                    }
                }
                let columns = row.properties.carried();
                let busy = columns
                    .as_ref()
                    .and_then(|s| s.get(PropId::AccessibilityBusy as u16));
                let flags = k::ce_origin_flags(
                    site.is_some(),
                    keyword(control),
                    row.properties.role() == Some(exact_scene::Role::Log as u32),
                    keyword(string(StringProperty::RoleTokens).as_deref()),
                    matches!(
                        busy,
                        Some(exact_core::scene_delta::columns::Value::Bool(true))
                    ),
                    keyword(carried_str(&row, PropId::AccessibilityBusy).as_deref()),
                    keyword(carried_str(&row, PropId::Markup).as_deref()),
                    declaration.is_some(),
                    press,
                    key,
                    negative_tab_index(&row),
                )
                .unwrap();
                let style = reader.computed_style(slot);
                let mut style_fields = (0, 0, 0, 0, 0, 0);
                if let Some(s) = &style {
                    style_fields = (
                        u32::from_le_bytes(s.border_style),
                        s.opacity().to_bits(),
                        s.text_decoration_line(),
                        s.text.face.slant,
                        s.white_space(),
                        s.text_overflow(),
                    );
                }
                let paint = site
                    .and_then(|s| reader.paint(s.declaration, &row, [node.width, node.height]))
                    .and_then(|p| p.opacity);
                let bottom = reader
                    .reader_extended(slot)
                    .and_then(|e| e.scroll.map(|s| s.overflow_bottom));
                let meta = k::ce_origin_node(
                    1,
                    flags,
                    style.is_some(),
                    style_fields.0,
                    style_fields.1,
                    style_fields.2,
                    style_fields.3,
                    style_fields.4,
                    style_fields.5,
                    paint.is_some(),
                    paint.unwrap_or_default().to_bits(),
                    bottom.is_some(),
                    bottom.unwrap_or_default(),
                )
                .unwrap();
                raw_rows.push(k::CeOriginEntry {
                    number: node.node,
                    meta,
                });
                for value in [
                    string(StringProperty::Id),
                    string(StringProperty::TestId),
                    string(StringProperty::Href),
                    string(StringProperty::Placeholder),
                    string(StringProperty::Value),
                    string(StringProperty::ImageSource),
                    string(StringProperty::SemanticTag),
                    carried_str(&row, PropId::AccessibilityKeyShortcuts),
                    session.role(slot).and_then(|(_, n)| n.map(str::to_owned)),
                ] {
                    let first = u32::try_from(bytes.len()).unwrap();
                    let data = value.as_deref().unwrap_or_default().as_bytes();
                    fields.push(k::CeOriginText {
                        first,
                        count: data.len().try_into().unwrap(),
                        present: value.is_some() as u8,
                    });
                    bytes.extend_from_slice(data);
                }
            }
        }
        let mut rows = vec![k::CeOriginEntry::default(); raw_rows.len()];
        let mut labels = vec![k::CeOriginText::default(); raw_rows.len() * 8];
        let mut text = vec![0; bytes.len()];
        let mut order = vec![0; raw_rows.len()];
        let n = k::ce_origin_catalog(
            &raw_rows,
            &fields,
            &bytes,
            &mut order,
            &mut rows,
            &mut labels,
            &mut text,
        )
        .unwrap();
        let count = u32::try_from(n).expect("invalid companion source");
        let nodes = rows[..count as usize]
            .iter()
            .map(|row| {
                let meta = &row.meta;
                let f = meta.flags;
                let string = |i: usize| {
                    let s = &labels[(meta.strings as usize - 1) * 8 + i];
                    let lo = s.first as usize;
                    (s.present != 0).then(|| {
                        core::str::from_utf8(&text[lo..lo + s.count as usize])
                            .unwrap()
                            .to_owned()
                    })
                };
                (
                    row.number,
                    TerminalNodeMeta {
                        id: string(0),
                        test_id: string(1),
                        href: string(2),
                        placeholder: string(3),
                        value: string(4),
                        image_source: string(5),
                        semantic_tag: string(6),
                        aria_keyshortcuts: string(7),
                        secure: f & 1 != 0,
                        role_log: f & 2 != 0,
                        aria_busy: f & 4 != 0,
                        markup_markdown: f & 8 != 0,
                        has_press: f & 16 != 0,
                        has_key: f & 32 != 0,
                        negative_tab_index: f & 64 != 0,
                        border_style: meta.border_style.to_le_bytes(),
                        opacity: f32::from_bits(meta.opacity),
                        text_decoration_line: meta.decoration,
                        font_slant: meta.slant,
                        white_space: meta.white_space,
                        text_overflow: meta.overflow,
                        content_bottom: (f & 128 != 0).then(|| f32::from_bits(meta.content_bottom)),
                    },
                )
            })
            .collect::<BTreeMap<_, _>>();
        let stamp = k::ce_origin_snapshot(
            revision,
            &self.shell,
            open_modals.len() as u32,
            count,
        )
        .unwrap();
        TerminalCompanion {
            revision: stamp.revision,
            open_modals,
            nodes,
        }
    }
