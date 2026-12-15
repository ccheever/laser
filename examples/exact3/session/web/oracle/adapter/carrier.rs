fn sw_kind(record: &Record) -> u32 {
    match record {
        Record::Open(_) => 1,
        Record::Type { .. } => 2,
        Record::Build => 3,
        Record::Clock { .. } => 4,
        Record::SetStyle { .. } => 5,
        Record::SetToken { .. } => 6,
        Record::SelectNode(_) => 7,
        Record::Close => 8,
        Record::PublishedSite(_) | Record::Selected { .. } | Record::MountedAt { .. } => 9,
        Record::Scroll { .. } => 10,
        _ => 0,
    }
}
fn sw_slot(accepted: bool, current: &Option<PublicationDir>) -> &'static str {
    let mut dst = [0; 16];
    let first = current.as_ref().is_some_and(|d| {
        d.0.ends_with(if accepted { "accepted-a" } else { "reopen-a" })
    });
    let n = k::sw_slot(accepted, first, &mut dst).unwrap();
    ["accepted-a", "accepted-b", "reopen-a", "reopen-b"]
        .into_iter()
        .find(|s| s.as_bytes() == &dst[..n as usize])
        .unwrap()
}
fn sw_revision(design: &str, source: &str) -> String {
    let mut dst = [0; 16];
    assert!(k::sw_revision(design.as_bytes(), source.as_bytes(), &mut dst).unwrap());
    String::from_utf8(dst.into()).unwrap()
}
fn sw_flag(v: &serde_json::Value) -> u32 {
    v.as_bool().map_or(0, |b| 1 + b as u32)
}
impl Web {
    fn sw_retire(&mut self, dropping: bool, expected: bool) -> Result<(), String> {
        let mut last = 0;
        let mut failure = None;
        loop {
            last = k::sw_close(dropping, self.closed, expected, last, failure.is_none()).unwrap();
            let result = match last {
                0 => return Ok(()),
                1 => self
                    .exchange(
                        &Record::Close,
                        Candidate::Replay,
                        false,
                        &mut JournalDisposition::Keep,
                    )
                    .map(drop),
                2 => self.child.kill().map_err(|e| e.to_string()),
                3 => {
                    self.closed = true;
                    self.child.wait().map(drop).map_err(|e| e.to_string())
                }
                4 => std::fs::remove_dir_all(&self.dir).map_err(|e| e.to_string()),
                5 => {
                    self.leases.clear();
                    Ok(())
                }
                7 => return Err(format!("Reap web helper: {}", failure.unwrap())),
                8 => return Err(format!("Release session lease: {}", failure.unwrap())),
                _ => unreachable!(),
            };
            failure = result.err();
        }
    }
    fn sw_send(&mut self, record: Record, d: &mut JournalDisposition) -> Answer {
        let mut ready = false;
        loop {
            match k::sw_send(sw_kind(&record), self.closed, ready).unwrap() {
                1 => {
                    return self.refused(
                        exact_diag::ids::CLI_INTERNAL,
                        "The web host is closed; launch a new host".into(),
                    )
                }
                2 => match self.ready() {
                    Ok(()) => ready = true,
                    Err(e) => return self.refused(exact_diag::ids::SESSION_REFUSED, e),
                },
                3 => {
                    return Answer {
                        at: self.at,
                        result: Ok(Answered::Build(self.build.clone())),
                    }
                }
                4 => {
                    return Answer {
                        at: self.at,
                        result: Err(Box::new(self.about.refusal(record.verb().unwrap()))),
                    }
                }
                5 => return self.offer_style(record, None),
                0 => return self.answer_record(record, Candidate::Replay, false, d),
                _ => unreachable!(),
            }
        }
    }
}
