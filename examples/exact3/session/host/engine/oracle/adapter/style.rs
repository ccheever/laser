impl Interim {
    fn candidate(&self, dir: &Path, source: &[u8]) -> Result<Self, String> {
        let mut action = 0;
        let mut exists = false;
        loop {
            action = k::se_spawn(&self.capture.index, action, exists).unwrap();
            let item = (action >> 32) as u32;
            match action as u32 {
                1 => exact_session::copy_app(&self.copy, dir).map_err(|e| {
                    format!("copy {} to {}: {e}", self.copy.display(), dir.display())
                })?,
                2 => exists = dir.join(self.capture.path(item)).is_file(),
                3 => {
                    let path = dir.join(self.capture.path(item));
                    fs::write(&path, self.capture.get(item, false))
                        .map_err(|e| format!("{}: {e}", path.display()))?
                }
                4 => fs::write(dir.join("app.contract"), source).map_err(io)?,
                5 => return Self::start(dir.into(), Some(self)),
                _ => return Err("invalid launch capture".into()),
            }
        }
    }
    fn replay(&mut self, rows: &Journal) -> Done<(String, Pending)> {
        let mut action = k::se_walk(&rows.rows, 0, 99).unwrap();
        loop {
            let item = (action >> 32) as usize;
            match action as u32 {
                1 | 2 => {
                    let (mut r, want) = rows.get(item).ok_or_else(other)?;
                    if action as u32 == 2 {
                        let Record::Reply { capability: c, .. } = &mut r else {
                            return Err(other());
                        };
                        let mut pending = self.work()?;
                        let count = u32::try_from(pending.len()).map_err(|_| other())?;
                        let mut previous = 0;
                        let mut matched = false;
                        loop {
                            let next = k::se_find(count, previous, matched).unwrap();
                            match next {
                                0 => {
                                    *c = pending.swap_remove(previous as usize - 1).capability;
                                    break;
                                }
                                u32::MAX => return Err(refuse(note(8, &c.ticket.to_string(), ""))),
                                _ => {
                                    let a = &pending[next as usize - 1].capability;
                                    matched = k::se_live(
                                        c.ticket,
                                        c.session,
                                        c.owner,
                                        a.ticket,
                                        a.session,
                                        a.owner,
                                        c.kind == a.kind,
                                    )
                                    .unwrap();
                                    previous = next;
                                }
                            }
                        }
                    }
                    let answer = self.act(&r, &mut 0)?;
                    let actual = answer.reply_verdict().map_or(99, |v| v as u32);
                    action = k::se_walk(&rows.rows, action, actual).unwrap();
                    if action as u32 == 4 {
                        return Err(refuse(note(
                            9,
                            &format!("{answer:?}"),
                            &format!("{:?}", want.unwrap()),
                        )));
                    }
                }
                3 => {
                    self.present()?;
                    action = k::se_walk(&rows.rows, action, 99).unwrap();
                }
                5 => break,
                _ => return Err(other()),
            }
        }
        let mut step = 0;
        let mut url = String::new();
        loop {
            step = k::se_drain(step).unwrap();
            match step {
                1 => self.present()?,
                2 => {
                    self.call(Op::TakeCancelled)?;
                }
                3 => self.about.design = revision(&self.copy).map_err(internal)?,
                4 => url = reply!(self, Op::Url, Said::Url),
                5 => return Ok((url, self.work()?)),
                _ => return Err(other()),
            }
        }
    }
    fn styled(
        &mut self,
        r: &Record,
        wanted: Option<&str>,
        mut commit: Option<Box<dyn FnOnce() -> Result<(), String> + '_>>,
    ) -> Done<(Answered, String, Pending)> {
        let Record::SetStyle {
            test_id,
            property,
            value,
        } = r
        else {
            return Err(other());
        };
        let mut after = String::new();
        let mut dir = PathBuf::new();
        let mut candidate = None;
        let mut error = None;
        let mut result = None;
        let mut step = 0;
        loop {
            step = k::se_style(&mut self.state, step, wanted.is_some(), error.is_none()).unwrap();
            match step {
                1 => {
                    let path = self.copy.join("app.contract");
                    let before =
                        fs::read(&path).map_err(|e| refuse(format!("{}: {e}", path.display())))?;
                    let mut held = [0; 16];
                    let wanted = wanted.unwrap();
                    if !k::se_preimage(&before, wanted.as_bytes(), &mut held).unwrap() {
                        return Err(refuse(note(
                            10,
                            std::str::from_utf8(&held).unwrap(),
                            wanted,
                        )));
                    }
                }
                2 => {
                    use exact_session::edit::Refusal;
                    after = exact_session::edit::check_in_capture(
                        &self.copy, ENGINE, test_id, property, value,
                    )
                    .map_err(|e| match e {
                        Refusal::TargetAt(..) => Box::new(e.diagnostic()),
                        Refusal::Target(_) => missing(e.message()),
                        _ => refuse(e.message()),
                    })?
                    .after
                }
                3 => {
                    dir = self.root.join(format!("c{}", self.state[4]));
                    match self.candidate(&dir, after.as_bytes()) {
                        Ok(c) => candidate = Some(c),
                        Err(e) => error = Some(refuse(e)),
                    }
                }
                4 => error = candidate.as_mut().unwrap().replay(&self.journal).err(),
                5 => {
                    let c = candidate.take().unwrap();
                    let _ = c.client.call(Op::Close);
                }
                6 => {
                    let _ = fs::remove_dir_all(&dir);
                }
                7 => commit.take().unwrap()().map_err(refuse)?,
                8 => {
                    let p = self.copy.join("app.contract");
                    fs::write(&p, &after).map_err(|e| internal(format!("{}: {e}", p.display())))?;
                }
                9 => self.reopen()?,
                10 => {
                    let rows = std::mem::take(&mut self.journal);
                    let replayed = self.replay(&rows);
                    self.journal = rows;
                    result = Some(replayed?);
                }
                11 => {
                    let (url, work) = result.unwrap();
                    return Ok((Answered::StyleSet(Applied::Replayed), url, work));
                }
                12 => return Err(refuse(note(12, &self.state[1].to_string(), ""))),
                _ => return Err(error.unwrap_or_else(other)),
            }
        }
    }
}
impl StagedStyle for Interim {
    fn staged_style(
        &mut self,
        record: Record,
        digest: &str,
        commit: Box<dyn FnOnce() -> Result<(), String> + '_>,
    ) -> Result<StyleAccepted, (Revisions, Box<Diagnostic>)> {
        if !k::se_stage_record(tag(&record)).unwrap() {
            unreachable!("only SetStyle enters staged_style")
        }
        let (ans, url, work) = self
            .styled(&record, Some(digest), Some(commit))
            .map_err(|e| (self.at(), e))?;
        let Answered::StyleSet(applied) = ans else {
            return Err((self.at(), other()));
        };
        if k::se_finish(&mut self.state, tag(&record), 99, 0, true, true, true).unwrap() & 1 != 0 {
            if let Err(e) = self.journal.try_push((record, None)) {
                self.state[0] -= 1;
                return Err((self.at(), e));
            }
        }
        Ok(StyleAccepted {
            at: self.at(),
            applied,
            url,
            work,
        })
    }
}
