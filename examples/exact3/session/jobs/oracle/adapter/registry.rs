use ses_bindings as k;

#[derive(Default)]
struct Registry {
    rows: Vec<u64>,
    data: Vec<u8>,
    slots: Vec<Work>,
}
impl Registry {
    fn len(&self) -> usize {
        self.slots.len()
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
        self.slots.push(work);
    }
    fn get(&self, id: u32) -> &Work {
        &self.slots[(id - 1) as usize]
    }
}

pub(crate) struct Handles {
    work: Registry,
    waits: Vec<u64>,
    waiting: Vec<Sender<Reply>>,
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
                message(1, &self.work.get(id).info.handle, host, 0),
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
        let work = &mut self.work.slots[(code as u32 - 1) as usize];
        work.info.state = match code >> 32 {
            1 => "passed",
            2 => "refused",
            _ => unreachable!(),
        }
        .into();
        work.info.verdict = Some(verdict);
        if let Ok(stage) = stage::read(&work.dir) {
            work.info.stage = stage.name;
            work.info.stage_elapsed_ms = elapsed(now_ms(), stage.started_at_ms);
        }
        stage::remove(&work.dir);
    }
    pub fn list(&self) -> Result<Vec<WorkHandle>, Refused> {
        (0..self.work.len())
            .map(|i| {
                let code = k::ses_handle_info(&self.work.rows, i as u32).unwrap();
                let work = self.work.get(code as u32);
                let mut info = work.info.clone();
                if code >> 32 == 0 {
                    let stage =
                        stage::read(&work.dir).map_err(|e| Refused::new(Code::Malformed, e))?;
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
        let error = match tag {
            1 => {
                self.waiting.push(tell);
                return;
            }
            0 => Refused::new(Code::Busy, message(0, &handle, "", 0)),
            -2 => Refused::new(Code::Malformed, message(2, &handle, "", 0)),
            _ => panic!("invalid wait loan or session clock {tag}"),
        };
        let _ = tell.send(Reply {
            seq,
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
            let tell = senders.next().expect("one sender per pending wait");
            let work = self.work.get(ticket as u32);
            let result = match action {
                1 => {
                    self.waiting.push(tell);
                    continue;
                }
                2 => Ok(Answer::OpenDone(work.info.verdict.clone().unwrap())),
                3 | 4 => {
                    let last = if action == 3 {
                        stage::read(&work.dir)
                    } else {
                        Ok(stage::Stage {
                            name: work.info.stage.clone(),
                            started_at_ms: elapsed(now_ms(), work.info.stage_elapsed_ms),
                        })
                    };
                    let text = match last {
                        Ok(s) => message(
                            3,
                            &work.info.handle,
                            &s.name,
                            elapsed(now_ms(), s.started_at_ms),
                        ),
                        Err(e) => message(4, &work.info.handle, &e, 0),
                    };
                    Err(Refused::new(Code::Missed, text))
                }
                5 => {
                    let _ = tell.send(crate::refused(seq, Code::Closed, crate::CLOSED));
                    continue;
                }
                _ => unreachable!(),
            };
            let checkpoint = work
                .info
                .verdict
                .as_ref()
                .and_then(|v| v.result["checkpoint"].as_str())
                .unwrap_or(checkpoint)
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
        for work in &self.work.slots {
            stage::remove(&work.dir)
        }
        self.scan("", true);
    }
}
