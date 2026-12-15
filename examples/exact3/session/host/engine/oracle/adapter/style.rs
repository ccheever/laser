impl Interim {
    fn candidate(&self, dir: &Path, source: &[u8]) -> Result<Self, String> {
        exact_session::copy_app(&self.copy, dir)
            .map_err(|e| format!("copy {} to {}: {e}", self.copy.display(), dir.display()))?;
        for (rel, b) in &self.designs {
            let path = dir.join(rel);
            if path.is_file() {
                fs::write(&path, b).map_err(|e| format!("{}: {e}", path.display()))?
            }
        }
        fs::write(dir.join("app.contract"), source).map_err(io)?;
        Self::start(dir.into(), Some(self))
    }
    fn replay(&mut self, rows: &[Entry]) -> Done<(String, Pending)> {
        for (row, want) in rows {
            let mut r = row.clone();
            let t = tag(&r);
            let expected = want.map_or(99, |v| v as u32);
            match k::se_replay(t, expected, 99, false).unwrap() {
                0 => continue,
                2 => {
                    let Record::Reply { capability: c, .. } = &mut r else {
                        return Err(other());
                    };
                    *c = self
                        .work()?
                        .into_iter()
                        .map(|w| w.capability)
                        .find(|a| {
                            k::se_live(
                                c.ticket,
                                c.session,
                                c.owner,
                                a.ticket,
                                a.session,
                                a.owner,
                                c.kind == a.kind,
                            )
                            .unwrap()
                        })
                        .ok_or_else(|| {
                            refuse(format!("the replay did not release request {}", c.ticket))
                        })?;
                }
                _ => {}
            }
            let answer = self.act(&r, &mut 0)?;
            let actual = answer.reply_verdict().map_or(99, |v| v as u32);
            if k::se_replay(t, expected, actual, true).unwrap() == 4 {
                return Err(refuse(format!(
                    "the replayed reply answered {answer:?}, expected {:?}",
                    want.unwrap()
                )));
            }
            self.present()?;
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
                3 => {
                    self.about.design =
                        exact_session_host::revision(&self.copy).map_err(internal)?
                }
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
            unreachable!("only SetStyle enters staged_style")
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
                    let held = exact_session_host::revision_of(&[], &before);
                    let wanted = wanted.unwrap();
                    if held != wanted {
                        return Err(refuse(format!("stale source preimage. The host built {held}, and the edit expects {wanted}. Close and open the host on the current source, then retry.")));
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
                10 => result = Some(self.replay(&self.journal.clone())?),
                11 => {
                    let (url, work) = result.unwrap();
                    return Ok((Answered::StyleSet(Applied::Replayed), url, work));
                }
                12 => {
                    return Err(refuse(format!(
                        "event {} is secure field input; reopen a checkpoint before it to edit",
                        self.state[1]
                    )))
                }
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
        let (ans, url, work) = self
            .styled(&record, Some(digest), Some(commit))
            .map_err(|e| (self.at(), e))?;
        let Answered::StyleSet(applied) = ans else {
            return Err((self.at(), other()));
        };
        if k::se_finish(&mut self.state, tag(&record), 99, 0, true, true, true).unwrap() & 1 != 0 {
            self.journal.push((record, None))
        }
        Ok(StyleAccepted {
            at: self.at(),
            applied,
            url,
            work,
        })
    }
}
