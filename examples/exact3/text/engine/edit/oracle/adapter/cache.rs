extern crate te_edit_cache;
use core::cell::RefCell;

// These are typed loans for the provider. The session returns the IDs of
// the prepared generations it no longer needs, including discarded retries.
pub struct ParagraphState {
    view: String,
    styles: Vec<TextStyle>,
    styled: Option<StyledSource>,
    settings: Settings,
    lines: Vec<Line>,
    session: Rc<RefCell<te_edit_cache::host::Session>>,
    providers: Vec<Option<Rc<Artifact>>>,
    balance: Option<BalancePolicy>,
}

impl ParagraphState {
    fn key(&self, seed: &Option<Restart>) -> Vec<u32> {
        let Some(r) = seed else { return vec![] };
        let c = &r.bidi;
        let mut id = u32::MAX;
        for &(node, direction, align, style, culled) in &r.boxes {
            let (tag, word, percent) = source::encode_alignment(align);
            let [lo, hi, exponent] = percent.unwrap_or_default().te_edit_words();
            id = self
                .session
                .borrow_mut()
                .frame(
                    0,
                    id,
                    node.index,
                    node.generation,
                    style as u64,
                    (direction == Direction::Rtl) as u32,
                    culled as u32,
                    tag,
                    word,
                    lo,
                    hi,
                    exponent,
                )
                .unwrap();
            assert_ne!(id, u32::MAX);
        }
        let mut key = vec![
            u32::from_le_bytes([c.base, c.strong as u8, c.level, c.resolved as u8]),
            r.next_script,
            r.next_level.map_or(255, u32::from),
            r.previous_level.map_or(255, u32::from),
            id,
        ];
        key.extend(crate::linebreak::te_edit_pack(r.breaker));
        key.extend(crate::linebreak::te_edit_pack(r.after_lookahead));
        key
    }
    fn seed(&self) -> Option<Restart> {
        let mut k = [0; 11];
        let mut session = self.session.borrow_mut();
        if !session.seed(0, &mut k).unwrap() {
            return None;
        }
        let mut id = k[4];
        let mut boxes = vec![];
        while id != u32::MAX {
            let mut row = [0; 12];
            assert!(session.read_frame(0, id, &mut row).unwrap());
            let [parent, index, generation, tag, style, dir, culled, word, lo, hi, exponent, upper] =
                row;
            let mut d = [0; 10];
            d[8] = tag;
            d[9] = word;
            let p = AuthoredPercentage::te_edit_from_words([lo, hi, exponent]);
            boxes.push((
                NodeKey { index, generation },
                if dir == 0 {
                    Direction::Ltr
                } else {
                    Direction::Rtl
                },
                source::decode_alignment(&d, Some(p)),
                (style as u64 | (upper as u64) << 32) as usize,
                culled != 0,
            ));
            id = parent;
        }
        boxes.reverse();
        use exact_text_tables::BidiClass::*;
        let classes = [
            AL, AN, B, BN, CS, EN, ES, ET, FSI, L, LRE, LRI, LRO, NSM, ON, PDF, PDI, R, RLE, RLI,
            RLO, S, WS,
        ];
        let [base, strong, level, resolved] = k[0].to_le_bytes();
        let level_opt = |v: u32| (v != 255).then_some(v as u8);
        Some(Restart {
            boxes,
            bidi: bidi::Checkpoint {
                byte: 0,
                base,
                strong: classes[strong as usize],
                level,
                resolved: classes[resolved as usize],
            },
            next_script: k[1],
            next_level: level_opt(k[2]),
            previous_level: level_opt(k[3]),
            breaker: crate::linebreak::te_edit_unpack(&k[5..8]),
            after_lookahead: crate::linebreak::te_edit_unpack(&k[8..]),
        })
    }
    fn attach(&mut self, p: &Rc<Artifact>) {
        let core = self.session.borrow_mut().prepare(0).unwrap();
        assert_eq!(core as usize, self.providers.len());
        self.providers.push(Some(p.clone()));
    }
    fn release(&mut self) {
        loop {
            let slot = self.session.borrow_mut().reclaim(0).unwrap();
            if slot == u32::MAX {
                break;
            }
            drop(self.providers[slot as usize].take().unwrap())
        }
    }
    fn save(&mut self, local: Range<usize>, l: &Line, r: &Option<Restart>) {
        let key = self.key(r);
        assert!(self
            .session
            .borrow_mut()
            .save(
                0,
                local.start.try_into().unwrap(),
                local.end.try_into().unwrap(),
                l.source.start.try_into().unwrap(),
                l.source.end.try_into().unwrap(),
                l.bytes.start.try_into().unwrap(),
                l.block.raw(),
                &key
            )
            .unwrap());
    }
    fn install(&mut self, p: &Rc<Artifact>, lines: Vec<Line>) {
        self.attach(p);
        for l in &lines {
            let r = restart(p, l.bytes.start);
            self.save(l.bytes.clone(), l, &r);
        }
        assert_eq!(self.session.borrow_mut().settle(0).unwrap(), 0);
        assert!(self
            .session
            .borrow_mut()
            .commit(0, b"", &mut [0; 10])
            .unwrap());
        self.lines = lines;
        self.release();
    }

    fn build(
        text: String,
        items: &Items,
        styles: Vec<TextStyle>,
        settings: Settings,
        epoch: Epoch,
        shaper: &mut dyn Shaper,
        exclusions: Option<&Exclusions<'_>>,
        styled: Option<StyledSource>,
    ) -> Result<Self, LayoutRefusal> {
        let p = Artifact::new(Prepared::new_editable(items, &styles, settings, shaper)?);
        let lines = p.layout(shaper, exclusions);
        let mut session = te_edit_cache::host::Session::new(1).unwrap();
        session.create(0).unwrap();
        assert!(session
            .open(
                0,
                text.as_bytes(),
                epoch.0,
                styled.is_some(),
                exclusions.is_some()
            )
            .unwrap());
        let mut state = Self {
            view: Default::default(),
            styles,
            styled,
            settings: p.settings.clone(),
            lines: vec![],
            session: Rc::new(RefCell::new(session)),
            providers: vec![],
            balance: None,
        };
        state.install(&p, lines);
        state.publish_text();
        Ok(state)
    }
    pub fn new(
        text: String,
        style: TextStyle,
        settings: Settings,
        epoch: Epoch,
        shaper: &mut dyn Shaper,
        exclusions: Option<&Exclusions<'_>>,
    ) -> Result<Self, LayoutRefusal> {
        let items = Items::plain(&text);
        Self::build(
            text,
            &items,
            vec![style],
            settings,
            epoch,
            shaper,
            exclusions,
            None,
        )
    }
    pub fn with_items(
        text: String,
        items: &Items,
        styles: Vec<TextStyle>,
        settings: Settings,
        epoch: Epoch,
        shaper: &mut dyn Shaper,
        exclusions: Option<&Exclusions<'_>>,
    ) -> Result<Self, LayoutRefusal> {
        let styled = StyledSource::new(&text, items);
        Self::build(
            text,
            items,
            styles,
            settings,
            epoch,
            shaper,
            exclusions,
            Some(styled),
        )
    }

    pub fn set_balance(
        &mut self,
        policy: BalancePolicy,
        shaper: &mut dyn Shaper,
    ) -> Result<(), LayoutRefusal> {
        if self
            .session
            .borrow_mut()
            .balance(0, self.styles[0].text_wrap == TextWrap::Balance)
            .unwrap()
        {
            let items = self.window(None, 0..self.text().len(), None);
            let p = Artifact::new(Prepared::prepare_editable(
                &items,
                &self.styles,
                self.settings.clone(),
                shaper,
                None,
            )?);
            let lines = p.balanced(shaper, policy);
            assert!(self.session.borrow_mut().policy(0, true).unwrap());
            self.install(&p, lines);
        } else {
            assert!(self.session.borrow_mut().policy(0, false).unwrap());
        }
        self.balance = Some(policy);
        Ok(())
    }
    // The Rust API lends a contiguous view until the next publication.
    fn publish_text(&mut self) {
        let mut s = self.session.borrow_mut();
        let mut bytes = vec![0; s.length(0).unwrap() as usize];
        assert!(s.snapshot(0, &mut bytes).unwrap());
        self.view = String::from_utf8(bytes).unwrap();
    }
    pub fn text(&self) -> &str {
        &self.view
    }
    pub fn lines(&self) -> &[Line] {
        &self.lines
    }
    pub fn epoch(&self) -> Epoch {
        Epoch(self.session.borrow_mut().epoch(0).unwrap())
    }

    fn expanded_edge(&mut self, byte: usize, left: bool) -> u32 {
        let byte = byte.try_into().unwrap();
        let mut row = [0; 3];
        if !self.session.borrow_mut().locate(0, byte, &mut row).unwrap() {
            return byte;
        }
        let p = self.providers[row[0] as usize].as_ref().unwrap();
        p.profile
            .borrow_mut()
            .expand(0, row[1], row[2], byte, left)
            .unwrap()
            .try_into()
            .unwrap()
    }
    fn window(&mut self, text: Option<&str>, range: Range<usize>, seed: Option<&Restart>) -> Items {
        let text = text.unwrap_or(&self.view);
        let Some(styled) = &mut self.styled else {
            return Items::plain(&text[range]);
        };
        let mut items = Items::default();
        if let Some(s) = seed {
            for &(node, direction, vertical_align, style, culled) in &s.boxes {
                items.push(
                    ItemKind::InlineBoxStart {
                        node,
                        direction,
                        continuation: true,
                        padding_start: LayoutUnit::ZERO,
                        border_start: LayoutUnit::ZERO,
                        margin_start: LayoutUnit::ZERO,
                        vertical_align,
                        paint_only: culled,
                    },
                    0..0,
                    style,
                );
            }
        }
        styled.window(&mut items, text, range);
        items
    }
    pub fn apply(
        &mut self,
        edit: EditReceipt,
        shaper: &mut dyn Shaper,
        exclusions: Option<&Exclusions<'_>>,
    ) -> Result<ReflowMetrics, EditError> {
        self.apply_in_environment(edit, shaper, exclusions, None)
    }
    pub fn apply_in_environment(
        &mut self,
        edit: EditReceipt,
        shaper: &mut dyn Shaper,
        exclusions: Option<&Exclusions<'_>>,
        revision: Option<EnvRevision>,
    ) -> Result<ReflowMetrics, EditError> {
        let epoch = self.session.borrow_mut().epoch(0).unwrap();
        match engine_k::te_edit_admit(
            self.text().as_bytes(),
            edit.range.start as u64,
            edit.range.end as u64,
            epoch,
            edit.epoch.0,
        )
        .unwrap()
        {
            0 => (),
            1 => return Err(EditError::StaleEpoch),
            2 => return Err(EditError::InvalidRange),
            _ => unreachable!(),
        }
        let local = shaper.fallback_is_edit_local();
        let cap = if local {
            shaper.fallback_window_limit()
        } else {
            0
        };
        let left = self.expanded_edge(edit.range.start, true);
        let right = self.expanded_edge(edit.range.end, false);
        let start = edit.range.start.try_into().unwrap();
        let end = edit.range.end.try_into().unwrap();
        let old_size = self.text().len().try_into().unwrap();
        let size = self
            .session
            .borrow_mut()
            .begin(
                0,
                edit.epoch.0,
                start,
                end,
                old_size,
                edit.new_text.len().try_into().unwrap(),
                left,
                right,
                revision.is_some(),
                revision.map_or(0, |r| r.0),
                exclusions.is_some(),
                local,
                cap as u64,
                self.styles[0].text_wrap == TextWrap::Balance,
                self.styles[0].unicode_bidi == UnicodeBidi::Plaintext,
            )
            .unwrap();
        let mut bytes = vec![0; usize::try_from(size).unwrap()];
        assert!(engine_k::te_edit_replace(
            self.text().as_bytes(),
            edit.new_text.as_bytes(),
            start,
            end,
            &mut bytes
        )
        .unwrap());
        let text = String::from_utf8(bytes).unwrap();
        if let Some(rich) = &mut self.styled {
            rich.apply(&edit);
        }
        loop {
            let mut args = [0; 7];
            assert!(self
                .session
                .borrow_mut()
                .window(0, text.as_bytes(), &mut args)
                .unwrap());
            let [begin, source, flat, block, limit, balanced, staged] = args;
            let seed = self.seed();
            let items = self.window(Some(&text), source as usize..limit as usize, seed.as_ref());
            let mut counted = CountShapes {
                inner: shaper,
                session: self.session.clone(),
            };
            let prepared = Prepared::prepare_editable(
                &items,
                &self.styles,
                self.settings.clone(),
                &mut counted,
                seed.as_ref().map(|s| (&s.bidi, s.breaker)),
            );
            let p = match prepared {
                Ok(p) => Artifact::new(p),
                Err(why) => {
                    assert!(self
                        .session
                        .borrow_mut()
                        .refuse(0, text.as_bytes())
                        .unwrap());
                    if let Some(rich) = &mut self.styled {
                        rich.finish(staged == 0);
                    }
                    if staged == 0 {
                        self.publish_text();
                    }
                    return Err(EditError::Layout(why));
                }
            };
            self.attach(&p);
            let mut job = p.synchronous_job();
            job.block = LayoutUnit::from_raw(block as i32);
            job.continuation = begin > 0;
            let mut chosen = (balanced != 0)
                .then(|| p.balanced(&mut counted, self.balance.unwrap()).into_iter());
            let mut lines = vec![];
            loop {
                let mut line = if let Some(lines) = &mut chosen {
                    let Some(l) = lines.next() else { break };
                    l
                } else {
                    match job.next(&p, &mut counted, exclusions, &mut Budget::new(u32::MAX)) {
                        Poll::Pending => continue,
                        Poll::Ready(None) => break,
                        Poll::Ready(Some(l)) => l,
                    }
                };
                let bytes = line.bytes.clone();
                let end = bytes.end;
                place(
                    &mut self.session.borrow_mut(),
                    &mut line,
                    source as isize,
                    flat as isize,
                    LayoutUnit::ZERO,
                );
                let r = if bytes.start == 0 {
                    seed.clone()
                } else {
                    restart(&p, bytes.start)
                };
                self.save(bytes, &line, &r);
                let j = self
                    .session
                    .borrow_mut()
                    .candidate(
                        0,
                        line.source.start.try_into().unwrap(),
                        line.source.end.try_into().unwrap(),
                    )
                    .unwrap();
                let flat = line.bytes.end;
                lines.push(line);
                if j != u32::MAX {
                    let key = self.key(&restart(&p, end));
                    if self
                        .session
                        .borrow_mut()
                        .accept(0, j, flat.try_into().unwrap(), job.block.raw(), &key)
                        .unwrap()
                    {
                        break;
                    }
                }
            }
            let action = self.session.borrow_mut().settle(0).unwrap();
            match action {
                1 => {
                    self.release();
                    continue;
                }
                0 => (),
                _ => panic!("edit cache refused"),
            }
            let mut summary = [0; 10];
            assert!(self
                .session
                .borrow_mut()
                .commit(0, text.as_bytes(), &mut summary)
                .unwrap());
            let [begin, stop, delta, flat, block, existing, new, runs, revisited, emitted] =
                summary;
            let span = begin as usize..stop as usize;
            for l in &mut self.lines[span.end..] {
                place(
                    &mut self.session.borrow_mut(),
                    l,
                    delta as isize,
                    flat as isize,
                    LayoutUnit::from_raw(block as i32),
                )
            }
            self.lines.splice(span.clone(), lines);
            self.release();
            if let Some(rich) = &mut self.styled {
                rich.finish(true);
            }
            self.publish_text();

            return Ok(ReflowMetrics {
                existing_cp_in_windows: existing as usize,
                new_cp_in_windows: new as usize,
                runs_reshaped: runs as usize,
                existing_lines_revisited: revisited as usize,
                new_lines_emitted: emitted as usize,
            });
        }
    }
}
