use ses_bindings as k;

use std::os::unix::ffi::OsStrExt;

fn region(data: &[u8], r: k::SesJobsRange) -> &[u8] {
    &data[r.start as usize..][..r.size as usize]
}

#[derive(Default)]
struct Registry {
    rows: Vec<u64>,
    data: Vec<u8>,
    owners: Vec<k::SesJobsPayload>,
    bytes: Vec<u8>,
    // Only these two foreign types lack lossless typed session storage.
    foreign: Vec<Option<(serde_json::Value, Vec<exact_diag::Diagnostic>)>>,
    records: Vec<k::SesWorkRecord>,
}
impl Registry {
    fn len(&self) -> usize {
        self.owners.len()
    }
    fn key(&self, session: &str, verify: bool) -> String {
        let mut bytes = vec![0; session.len() + 18];
        let n = k::ses_handle_key(&self.rows, session.as_bytes(), verify, &mut bytes).unwrap();
        bytes.truncate(usize::try_from(n).expect("u32 ticket fits in ten digits"));
        String::from_utf8(bytes).unwrap()
    }
    fn insert(&mut self, key: String, work: Work) {
        self.rows.resize(2 + 6 * (self.len() + 1), 0);
        self.data
            .resize(self.data.len() + key.len() + work.info.host.len(), 0);
        let id = k::ses_handle_start(
            &mut self.rows,
            &mut self.data,
            key.as_bytes(),
            work.info.host.as_bytes(),
        )
        .unwrap();
        assert_eq!(id, self.len() as i64 + 1);
        let ticket = u32::try_from(id).unwrap();
        self.records.push(Default::default());
        assert!(k::ses_jobs_admit(
            &mut self.records,
            ticket,
            ticket,
            u32::from(work.info.kind == "verify"),
            work.info.started_at_ms
        )
        .unwrap());
        self.owners.push(Default::default());
        assert!(k::ses_jobs_attach(&mut self.owners, &self.rows, ticket).unwrap());
        self.foreign.push(None);
        self.store(ticket, 1, work.dir.as_os_str().as_bytes(), 0);
        self.store(ticket, 2, work.info.url.as_bytes(), 0);
        self.store(
            ticket,
            3,
            work.info.stage.as_bytes(),
            work.info.stage_elapsed_ms,
        );
    }
    fn store(&mut self, ticket: u32, field: u32, bytes: &[u8], elapsed: u64) {
        let mut offset = 0;
        loop {
            let part = &bytes[offset..][..(bytes.len() - offset).min(u32::MAX as usize)];
            let at = self.bytes.len();
            self.bytes.resize(at + part.len(), 0);
            assert!(k::ses_jobs_store(
                &mut self.owners,
                ticket,
                field,
                at as u64,
                offset as u64,
                elapsed,
                part,
                &mut self.bytes[at..]
            )
            .unwrap());
            offset += part.len();
            if offset == bytes.len() {
                break;
            }
        }
    }
    fn get(&self, id: u32) -> &k::SesJobsPayload {
        &self.owners[(id - 1) as usize]
    }
    fn directory(&self, r: &k::SesJobsPayload) -> &std::path::Path {
        std::path::Path::new(std::ffi::OsStr::from_bytes(region(
            &self.bytes,
            r.directory,
        )))
    }
    fn key_text(&self, r: k::SesJobsRange) -> &str {
        std::str::from_utf8(region(&self.data, r)).unwrap()
    }
    fn text(&self, r: k::SesJobsRange) -> &str {
        std::str::from_utf8(region(&self.bytes, r)).unwrap()
    }
    fn verdict(&self, id: u32) -> Option<OpenVerdict> {
        let (result, findings) = self.foreign[(id.checked_sub(1)?) as usize].as_ref()?;
        Some(OpenVerdict {
            result: result.clone(),
            findings: findings.clone(),
            text: self.text(self.get(id).text).into(),
        })
    }
}

pub(crate) struct Handles {
    work: Registry,
    waits: Vec<u64>,
    waiting: Vec<(k::SesWaitSender, Sender<Reply>)>,
    workers: Vec<JoinHandle<()>>,
    origin: Instant,
}
impl Default for Handles {
    fn default() -> Self {
        Self {
            work: Registry::default(),
            waits: vec![],
            waiting: vec![],
            workers: vec![],
            origin: Instant::now(),
        }
    }
}

fn message(tag: u32, key: &str, detail: &str, elapsed: u64) -> String {
    let mut dst = vec![0; key.len() + detail.len() + 96];
    let n =
        k::ses_handle_message(tag, key.as_bytes(), detail.as_bytes(), elapsed, &mut dst).unwrap();
    dst.truncate(usize::try_from(n).expect("known handle diagnostic"));
    String::from_utf8(dst).unwrap()
}

fn elapsed(now: u64, start: u64) -> u64 {
    k::ses_handle_elapsed(now, start).unwrap()
}

impl Handles {
    fn tick(&self, at: Instant) -> u64 {
        at.saturating_duration_since(self.origin)
            .as_nanos()
            .try_into()
            .expect("session lifetime in nanoseconds")
    }
    pub fn blocked_host(&self, host: &str) -> Option<Refused> {
        let id = k::ses_handle_blocked(&self.work.rows, &self.work.data, host.as_bytes()).unwrap();
        (id != 0).then(|| {
            Refused::new(
                Code::Busy,
                message(1, self.work.key_text(self.work.get(id).key), host, 0),
            )
        })
    }
    pub fn finish(&mut self, handle: &str, verdict: OpenVerdict, finished: Instant) {
        let at = self.tick(finished);
        let code = k::ses_handle_finish(
            &mut self.work.rows,
            &self.work.data,
            handle.as_bytes(),
            verdict.findings.is_empty(),
            at,
        )
        .unwrap();
        let ticket = code as u32;
        let state = k::ses_jobs_complete(
            &mut self.work.records,
            ticket,
            ticket,
            u32::from(!verdict.findings.is_empty()),
            at,
        )
        .unwrap();
        let slot = self.work.records[(ticket - 1) as usize].work.directory;
        assert_eq!(u64::from(state), code >> 32);
        let path = self.work.directory(self.work.get(slot));
        let stage = stage::read(path);
        let now = now_ms();
        stage::remove(path);
        if let Ok(stage) = stage {
            self.work.store(
                slot,
                3,
                stage.name.as_bytes(),
                elapsed(now, stage.started_at_ms),
            );
        }
        self.work.store(slot, 4, verdict.text.as_bytes(), 0);
        if let Some(v) = verdict.result["checkpoint"].as_str() {
            self.work.store(slot, 5, v.as_bytes(), 0);
        }
        self.work.foreign[(slot - 1) as usize] = Some((verdict.result, verdict.findings));
    }
    pub fn list(&self) -> Result<Vec<WorkHandle>, Refused> {
        (0..self.work.len())
            .map(|i| {
                let code = k::ses_handle_info(&self.work.rows, i as u32).unwrap();
                let record = self.work.records[(code as u32 - 1) as usize];
                let work = self.work.get(record.work.directory);
                let mut info = WorkHandle {
                    handle: self.work.key_text(work.key).into(),
                    host: self.work.key_text(work.host).into(),
                    url: self.work.text(work.url).into(),
                    stage: self.work.text(work.stage).into(),
                    stage_elapsed_ms: work.elapsed,
                    verdict: self.work.verdict(record.verdict),
                    started_at_ms: record.started_ms,
                    kind: match record.kind {
                        0 => "open",
                        1 => "verify",
                        _ => unreachable!(),
                    }
                    .into(),
                    state: match record.state {
                        0 => "running",
                        1 => "passed",
                        2 => "refused",
                        _ => unreachable!(),
                    }
                    .into(),
                };
                if record.work.finished == 0 {
                    let stage = stage::read(self.work.directory(work))
                        .map_err(|e| Refused::new(Code::Malformed, e))?;
                    info.stage = stage.name;
                    info.stage_elapsed_ms = elapsed(now_ms(), stage.started_at_ms);
                }
                Ok(info)
            })
            .collect()
    }
    pub fn wait(
        &mut self,
        seq: u64,
        handle: String,
        within_ms: u64,
        tell: Sender<Reply>,
        checkpoint: String,
    ) {
        self.waits.resize(3 + 3 * (self.waiting.len() + 1), 0);
        let now = self.tick(Instant::now());
        let tag = k::ses_handle_wait(
            &self.work.rows,
            &self.work.data,
            handle.as_bytes(),
            within_ms,
            now,
            seq,
            &mut self.waits,
        )
        .unwrap();
        let mut right = k::ses_jobs_sender(seq, 1).unwrap();
        let error = match tag {
            1 => {
                self.waiting.push((right, tell));
                return;
            }
            0 => Refused::new(Code::Busy, message(0, &handle, "", 0)),
            -2 => Refused::new(Code::Malformed, message(2, &handle, "", 0)),
            _ => panic!("invalid wait loan or session clock {tag}"),
        };
        assert_eq!(
            k::ses_jobs_take(std::slice::from_mut(&mut right), 0, tag, false).unwrap(),
            1
        );
        let _ = tell.send(Reply {
            seq: right.seq,
            checkpoint,
            result: Err(error),
        });
    }
    pub fn deadline(&self) -> Option<Instant> {
        let tick = k::ses_handle_deadline(&self.waits).unwrap();
        (tick != u64::MAX).then(|| self.origin + Duration::from_nanos(tick))
    }
    pub fn wake(&mut self, checkpoint: &str) {
        self.scan(checkpoint, false)
    }
    fn scan(&mut self, checkpoint: &str, closed: bool) {
        let mut senders = std::mem::take(&mut self.waiting).into_iter();
        loop {
            let mut event = [0; 2];
            let now = self.tick(Instant::now());
            let action =
                k::ses_handle_wake(&self.work.rows, &mut self.waits, now, closed, &mut event)
                    .unwrap();
            if action == 0 {
                break;
            }
            let [seq, ticket] = event;
            let (mut right, tell) = senders.next().expect("one sender per pending wait");
            let work = self.work.get(ticket as u32);
            assert_eq!(right.seq, seq);
            if action == 1 {
                self.waiting.push((right, tell));
                continue;
            }
            let observed = (work.observed != 0).then(|| self.work.text(work.checkpoint));
            assert_eq!(
                k::ses_jobs_take(
                    std::slice::from_mut(&mut right),
                    0,
                    action,
                    observed.is_some()
                )
                .unwrap(),
                1
            );
            let result = match action {
                2 => {
                    let slot =
                        k::ses_jobs_result(&self.work.records, ticket as u32, u64::MAX).unwrap();
                    Ok(Answer::OpenDone(self.work.verdict(slot).unwrap()))
                }
                3 | 4 => {
                    let last = if action == 3 {
                        stage::read(self.work.directory(work))
                    } else {
                        Ok(stage::Stage {
                            name: self.work.text(work.stage).into(),
                            started_at_ms: elapsed(now_ms(), work.elapsed),
                        })
                    };
                    let text = match last {
                        Ok(s) => message(
                            3,
                            self.work.key_text(work.key),
                            &s.name,
                            elapsed(now_ms(), s.started_at_ms),
                        ),
                        Err(e) => message(4, self.work.key_text(work.key), &e, 0),
                    };
                    Err(Refused::new(Code::Missed, text))
                }
                5 => {
                    let _ = tell.send(crate::refused(seq, Code::Closed, crate::CLOSED));
                    continue;
                }
                _ => unreachable!(),
            };
            let checkpoint = match right.checkpoint {
                1 => checkpoint,
                2 => observed.unwrap(),
                _ => unreachable!(),
            }
            .into();
            let _ = tell.send(Reply {
                seq,
                checkpoint,
                result,
            });
        }
        assert!(senders.next().is_none());
    }
}

impl Drop for Handles {
    fn drop(&mut self) {
        for work in &self.work.owners {
            stage::remove(self.work.directory(work))
        }
        self.scan("", true);
    }
}
