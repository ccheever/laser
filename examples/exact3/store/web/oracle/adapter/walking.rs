        let families = self.families.clone();
        let Walking {
            walk,
            writer,
            changes,
            merge,
            pending,
            turn,
            ..
        } = w;
        assert!(crate::k::sw_walking_enter(turn).unwrap());
        let mut reply = 0;
        let mut step = None;
        loop {
            reply = match crate::k::sw_walking_turn(turn, reply).unwrap() {
                0 => return Ok(None),
                1 => u32::from(self.drain(files, inputs, cutter, writer, out)?),
                2 => {
                    if let Some(written) = stopped(walk.stop, out, writer, cutter, changes) {
                        return Ok(Some(written));
                    }
                    0
                }
                3 => u32::from(self.paused()),
                4 => {
                    let component = merge.as_mut().expect("an open component");
                    let row = match &mut component.collected {
                        Some(all) => Poll::Ready(all.pop_front()),
                        None => component.next(self, files, rows, changes)?,
                    };
                    match row {
                        Poll::Ready(Some(row)) => {
                            let delete = row.1.is_none();
                            *pending = Some((row, walk.to));
                            if delete { 3 } else { 1 }
                        }
                        Poll::Ready(None) => 0,
                        Poll::Pending => 2,
                    }
                }
                5 => {
                    let ((key, _, _, _), older) = pending.as_mut().expect("a pending delete");
                    match self.keeps_delete(files, older, key)? {
                        Some(true) => 1,
                        Some(false) => 0,
                        None => 2,
                    }
                }
                6 => {
                    let ((key, value, hash, form), _) = pending.take().expect("a pending row");
                    let (value, pointer) = self.apart(files, out, &key, value, form, changes)?;
                    writer.row(cutter, &families, key, value, hash, pointer);
                    self.note_held(writer.held.len() as u64, writer.bytes);
                    0
                }
                7 => {
                    let remain = |part: &Part| overlaps(older, part);
                    step = plan.next(remain);
                    match &step {
                        None => 0,
                        Some(Step::Rewrite { .. }) => 2,
                        Some(Step::Move(input, index)) => {
                            // Seeded: a moved part is copied, and the walk goes on from the top.
                            #[cfg(any(test, feature = "observe"))]
                            if self.seed == super::Seed::CopyMove {
                                let part = inputs[*input][*index].clone();
                                for (key, value, hash, pointer) in self.rows(files, &[part])? {
                                    writer.row(cutter, &families, key, value, hash, pointer);
                                }
                                self.drain(files, inputs, cutter, writer, out)?;
                                reply = 3;
                                continue;
                            }
                            let _ = (input, index);
                            1
                        }
                    }
                }
                8 => {
                    let Some(Step::Move(input, index)) = step.take() else { unreachable!() };
                    cutter.moved(input, index, &inputs[input][index]);
                    0
                }
                9 => {
                    let Some(Step::Rewrite { log, parts }) = step.take() else { unreachable!() };
                    #[allow(unused_mut)]
                    let mut component = Merge::new(log, inputs, &parts, self.merge_window());
                    #[cfg(any(test, feature = "observe"))]
                    if self.seed == super::Seed::CollectComponent {
                        let mut all = VecDeque::new();
                        while let Poll::Ready(Some(row)) =
                            component.next(self, files, rows, changes)?
                        {
                            all.push_back(row);
                        }
                        let bytes = (all.iter())
                            .map(|r| super::write::row_bytes(&r.0, r.1.as_deref()))
                            .sum();
                        self.note_held(all.len() as u64, bytes);
                        component.collected = Some(all);
                    }
                    *merge = Some(component);
                    0
                }
                10 => {
                    pending.take();
                    0
                }
                11 => {
                    *merge = None;
                    0
                }
                12 => {
                    cutter.finish();
                    0
                }
                13 => {
                    return Ok(Some(Written {
                        output: std::mem::take(&mut writer.output),
                        stopped: None,
                        kept: Vec::new(),
                        changes: std::mem::take(changes),
                    }))
                }
                14 => {
                    self.drain(files, inputs, cutter, writer, out)?;
                    0
                }
                _ => unreachable!(),
            };
        }
