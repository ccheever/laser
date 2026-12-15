impl<T: LayoutTree> LayoutJob<T> {
    pub(super) fn post(&mut self, w: &mut Work) -> Option<ShapeBatch> {
        let tables = self
            .state
            .shaping
            .get_or_insert_with(|| Box::<ShapeTables>::default())
            .tables_mut();
        let p = w.posting.as_mut().unwrap().posting();
        let frame = w.stack.last_mut().unwrap();
        let mut state = [
            0,
            crate::job::job_count(w.received),
            u64::from(w.next_run),
            0,
            0,
        ];
        let mut input = None;
        let mut node = NodeKey::default();
        let mut cached = None;
        let mut hit = None;
        let mut action = 0;
        let mut reply = (
            u64::from(p.held.is_some() || p.inputs.len() != 0),
            false,
            false,
        );
        loop {
            action = k::la_jobs_post(&mut state, action, reply.0, reply.1, reply.2).unwrap();
            w.received = state[1] as usize;
            w.next_run = u32::try_from(state[2]).unwrap();
            reply = match action {
                1 => match p.held.take() {
                    Some((n, i, c, offset)) => {
                        node = n;
                        input = Some(i);
                        cached = Some(c);
                        (crate::job::job_count(offset), false, true)
                    }
                    None => {
                        let (n, i) = p.inputs.next().unwrap();
                        let reuse = p
                            .shared_text
                            .as_ref()
                            .is_some_and(|(s, _)| s.ptr_eq(&i.paragraph));
                        let valid = valid_request(&i);
                        node = n;
                        input = Some(i);
                        (valid.into(), reuse, false)
                    }
                },
                2 => {
                    input.as_mut().unwrap().paragraph = p.shared_text.as_ref().unwrap().1.clone();
                    (0, false, false)
                }
                3 => {
                    let text = &input.as_ref().unwrap().paragraph;
                    cached = tables.standing(text.hash()).cloned();
                    (
                        cached.is_some().into(),
                        cached.as_ref().is_some_and(|c| c.ptr_eq(text)),
                        p.distinct.as_ref().is_some_and(|d| d.ptr_eq(text)),
                    )
                }
                4 => {
                    let c = cached.as_ref().unwrap();
                    let text = &input.as_ref().unwrap().paragraph;
                    let stands = tables.standing(text.hash());
                    (
                        {
                            let start = state[3] as usize;
                            let end =
                                k::la_jobs_window(state[3], text.len() as u64).unwrap() as usize;
                            k::la_jobs_compare(
                                &text.as_bytes()[start..end],
                                c.as_bytes().get(start..end).unwrap_or_default(),
                                state[3],
                                text.len() as u64,
                                c.len() as u64,
                            )
                            .unwrap()
                        },
                        stands.is_some_and(|s| s.ptr_eq(text)),
                        stands.is_some_and(|s| !s.ptr_eq(c)),
                    )
                }
                5 => {
                    let i = input.take().unwrap();
                    let c = if state[3] == 0 {
                        tables.standing(i.paragraph.hash()).unwrap().clone()
                    } else {
                        cached.take().unwrap()
                    };
                    p.held = Some((node, i, c, state[3] as usize));
                    return None;
                }
                6 => {
                    let c = cached.take().unwrap();
                    let old = core::mem::replace(&mut input.as_mut().unwrap().paragraph, c.clone());
                    p.shared_text = Some((old, c));
                    (0, false, false)
                }
                7 => {
                    p.distinct = Some(input.as_ref().unwrap().paragraph.clone());
                    (0, false, false)
                }
                8 => {
                    hit = tables.lookup(input.as_ref().unwrap()).cloned();
                    (hit.is_some().into(), false, false)
                }
                9 => {
                    let (key, run) = hit.take().unwrap();
                    let i = input.take().unwrap();
                    if !key.paragraph.ptr_eq(&i.paragraph) {
                        p.shared_text = Some((i.paragraph, key.paragraph.clone()));
                    }
                    frame.shaping.push(Ok(run));
                    (u64::from(p.inputs.len() != 0), false, false)
                }
                10 => {
                    frame.shaping.push(Err(ShapeFailure::InvalidReply));
                    frame.provisional = Some(EstimateRevision(self.state.serial));
                    (u64::from(p.inputs.len() != 0), false, false)
                }
                11 => {
                    let ticket = ShapeTicket {
                        session: self.state.session,
                        generation: self.state.generation,
                        job_id: self.state.serial,
                        node,
                        epoch: self.tree.epoch(node),
                        run_index: u32::try_from(state[4]).unwrap(),
                    };
                    let i = input.take().unwrap();
                    p.tickets.push((ticket, (frame.shaping.len(), i.clone())));
                    p.batch.requests.push((ticket, i));
                    frame.shaping.push(Err(ShapeFailure::Unavailable));
                    (u64::from(p.inputs.len() != 0), false, false)
                }
                12 => return Some(w.posting.take().unwrap().finish(self.state.serial, tables)),
                13 => return None,
                14 => panic!("job run index exhausted"),
                15 => panic!("shape reply count exhausted"),
                _ => unreachable!(),
            };
        }
    }
}
