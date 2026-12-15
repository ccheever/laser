impl Web {
    fn tick(&mut self, event: u32, id: u64, at: Revisions) -> u64 {
        k::sw_session(&mut self.session, event, id, at.applied, at.presented).unwrap()
    }
    fn live(&self) -> Revisions {
        Revisions {
            applied: self.session[4],
            presented: self.session[5],
        }
    }
    fn record_position(&mut self, at: Revisions) {
        assert_eq!(self.tick(5, 0, at), 1);
        self.at = self.live();
    }
    fn sw_replay_driver(
        &mut self,
        replay: &mut exact_session_host::ReplayHost<'_>,
    ) -> Result<(), String> {
        let mut op = 0;
        let mut previous = None;
        let mut error = None;
        let mut slot = None;
        let mut candidate = None;
        let mut ready = None;
        let mut port = None;
        loop {
            op = k::sw_replay(op, error.is_none()).unwrap();
            let result: Result<(), String> = match op {
                0 => return Ok(()),
                1 => self.ready(),
                2 => self.sources.check_files_except(None),
                3 => {
                    let next = self.spare_publication();
                    let published = self.publish_replacement(self.design.launch_copy(), &next.1);
                    slot = Some(next);
                    published.map(|v| candidate = Some(v))
                }
                4 => {
                    if candidate.as_ref().unwrap().1 == self.launch_key {
                        Ok(())
                    } else {
                        Err(
                            "The inputs for the launch publication changed; open a new session"
                                .into(),
                        )
                    }
                }
                5 => self
                    .decision(
                        serde_json::json!({"begin_replay":slot.as_ref().unwrap().0,
                    "source_revision":self.launched_sources.revision()}),
                        "replayReady",
                    )
                    .map(|v| ready = Some(v)),
                6 => self
                    .claim_port(ready.as_ref().unwrap()["candidate_port"].as_u64())
                    .map(|v| port = Some(v)),
                7 => {
                    let (design, key) = candidate.take().unwrap();
                    let opened = build::launched(self.build.target.clone(), key);
                    previous = Some((
                        std::mem::replace(&mut self.design, design),
                        std::mem::replace(&mut self.current_design, self.launched_design.clone()),
                        std::mem::replace(&mut self.build, opened),
                        self.about.design.clone(),
                        std::mem::replace(&mut self.sources, self.launched_sources.clone()),
                        std::mem::take(&mut self.shifts),
                    ));
                    assert_eq!(self.tick(8, 0, self.at), 1);
                    self.at = self.live();
                    self.refresh_revision();
                    self.replaying = true;
                    let result = replay(self);
                    self.replaying = false;
                    result
                }
                8 => {
                    if self.build.key == previous.as_ref().unwrap().2.key {
                        Ok(())
                    } else {
                        Err(
                            "The replay's accepted publication inputs changed; open a new session"
                                .into(),
                        )
                    }
                }
                9 => self
                    .decision(serde_json::json!({"finish_replay":true}), "replaySettled")
                    .map(drop),
                10 => {
                    assert_eq!(self.tick(9, 0, self.at), 1);
                    self.replacement = Some(slot.take().unwrap().1);
                    self.replace_port(port.take().unwrap());
                    Ok(())
                }
                11 => {
                    (
                        self.design,
                        self.current_design,
                        self.build,
                        self.about.design,
                        self.sources,
                        self.shifts,
                    ) = previous.take().unwrap();
                    assert_eq!(self.tick(10, 0, self.at), 1);
                    self.at = self.live();
                    Ok(())
                }
                12 => return Err(self.discard_replay(error.unwrap())),
                13 => return Err(error.unwrap()),
                _ => unreachable!(),
            };
            if let Err(e) = result {
                error = Some(e)
            }
        }
    }
}
