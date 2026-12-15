impl TextEdit {
    pub(super) fn poll(
        pending: &mut Option<Self>,
        _call: &'static str,
        _slot: SlotId,
        value: &str,
        previous: Option<&DriverText>,
        grid: bool,
    ) -> Result<core::task::Poll<Option<DriverText>>, CoreFault> {
        use core::task::Poll;
        #[cfg(debug_assertions)]
        let input = (value.as_ptr() as usize, value.len());
        #[cfg(debug_assertions)]
        let identity = pending.as_ref().map_or((true, true), |e| {
            (e.call == _call, (e.slot, e.input) == (_slot, input))
        });
        #[cfg(not(debug_assertions))]
        let identity = (true, true);
        let prior = previous.map_or(&[][..], |s| s.as_bytes());
        let offset = pending.as_ref().map_or(0, |p| p.compared);
        let mut compared = [offset as u64];
        let copying = pending.as_ref().is_some_and(|p| p.copy.is_some());
        let action = if value.len() <= BYTES_PER_EDIT && prior.len() <= BYTES_PER_EDIT {
            let answer = cl_abi::cl_edit_poll(
                value.as_bytes(),
                prior,
                previous.is_some(),
                pending.is_some(),
                copying,
                identity.0,
                identity.1,
                offset as u32,
            )
            .unwrap();
            compared[0] = u64::from(answer as u32);
            (answer >> 32) as u32
        } else {
            fn window(bytes: &[u8], offset: usize) -> &[u8] {
                let rest = bytes.get(offset..).unwrap_or_default();
                &rest[..rest.len().min(BYTES_PER_EDIT)]
            }
            cl_abi::cl_edit_window(
                window(value.as_bytes(), offset),
                window(prior, offset),
                value.len() as u64,
                prior.len() as u64,
                previous.is_some(),
                pending.is_some(),
                copying,
                identity.0,
                identity.1,
                &mut compared,
            )
            .unwrap()
        };
        match action {
            1 => {
                *pending = None;
                return Ok(Poll::Ready(None));
            }
            2 => return Ok(Poll::Ready(Some(DriverText::default()))),
            3 => {
                let mut copy = TextCopy::new(value.len(), false)?;
                if !copy.advance(value)? {
                    return Err(CoreFault::IntegerOverflow);
                }
                return Ok(Poll::Ready(Some(copy.finish())));
            }
            7 => {
                assert!(identity.0, "text edit must finish before another call");
                panic!("text edit arguments changed")
            }
            _ => (),
        }
        let edit = pending.get_or_insert_with(|| Self {
            #[cfg(debug_assertions)]
            call: _call,
            #[cfg(debug_assertions)]
            slot: _slot,
            #[cfg(debug_assertions)]
            input,
            #[cfg(debug_assertions)]
            mount: None,
            compared: 0,
            copy: None,
        });
        edit.compared = compared[0] as usize;
        match action {
            0 => return Ok(Poll::Pending),
            4 | 5 => {
                match TextCopy::new(value.len(), grid) {
                    Ok(copy) => edit.copy = Some(Box::new(copy)),
                    Err(e) => {
                        *pending = None;
                        return Err(e);
                    }
                }
                if action == 4 {
                    return Ok(Poll::Pending);
                }
            }
            6 => (),
            _ => unreachable!(),
        }
        match edit.copy.as_mut().unwrap().advance(value) {
            Ok(false) => return Ok(Poll::Pending),
            Ok(true) => (),
            Err(e) => {
                *pending = None;
                return Err(e);
            }
        }
        Ok(Poll::Ready(Some(
            pending.take().unwrap().copy.unwrap().finish(),
        )))
    }

    pub(super) fn retire(self, arena: &FragmentArena) {
        if cl_abi::cl_text_work(
            3,
            0,
            0,
            self.copy.is_some(),
            self.copy.as_ref().is_some_and(|c| c.histogram.is_some()),
        )
        .unwrap()
        {
            match self.copy.unwrap().histogram.unwrap().pending {
                PendingLines::Single(rows) => arena.retire_values(rows),
                PendingLines::Windows { keys, totals } => {
                    arena.retire_values(keys);
                    arena.retire_values(totals);
                }
            }
        }
    }
}

impl CoreLayoutDriver {
    pub(super) async fn summarize_measured_text(
        &mut self,
        slices: &LayoutCheckpoints,
    ) -> Result<(), CoreFault> {
        let grid = self.measurer.borrow().uses_default_grid();
        let mut cursor = 0;
        let mut stage = 0;
        let mut id = SlotId::initial(0);
        let mut copy = None::<TextCopy>;
        let mut done = false;
        loop {
            let meta = if stage == 2 || stage == 5 {
                self.nodes.find(&slot_key(id))
            } else {
                None
            };
            let text = meta.and_then(|m| m.text.0.as_ref());
            let needed = cl_abi::cl_text_work(
                2,
                0,
                text.map_or(0, |d| d.lengths.len().try_into().unwrap()),
                text.is_some(),
                grid,
            )
            .unwrap();
            stage = cl_abi::cl_summary(
                stage,
                (self.releafed.len() - cursor).try_into().unwrap(),
                grid,
                meta.is_some(),
                meta.is_some_and(|m| m.is_caption),
                meta.is_some_and(|m| self.keeps_line_lengths(m.kind, &m.style)),
                needed,
                done,
                meta.is_some_and(|m| m.key.is_some()),
            )
            .unwrap();
            match stage {
                0 => return Ok(()),
                1 => slices.charge().await,
                2 => {
                    id = self.releafed[cursor];
                    cursor += 1;
                }
                3 => {
                    if copy.is_none() {
                        copy = Some(TextCopy::new(text.unwrap().value.len(), true)?);
                    }
                    slices.charge().await;
                }
                4 => {
                    done = copy
                        .as_mut()
                        .unwrap()
                        .advance(&self.nodes.find(&slot_key(id)).unwrap().text)?
                }
                5 => (),
                6 => return Err(CoreFault::StaleSlot),
                7 => {
                    let text = copy.take().unwrap().finish();
                    let m = meta.unwrap();
                    let key = m.key.unwrap();
                    let (leaf, first_line) = self.make_leaf(id, m.kind, &m.style, &text);
                    self.save_meta(id);
                    self.job.txn_set_leaf(key, Some(leaf));
                    let m = self.nodes.find_mut(&slot_key(id)).unwrap();
                    m.text = text;
                    m.first_line = Some(first_line);
                }
                _ => unreachable!(),
            }
        }
    }
}
