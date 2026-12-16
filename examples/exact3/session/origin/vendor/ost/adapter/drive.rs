use super::*;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ended {
    pub unsaved: usize,
    pub refused: usize,
    pub unconfirmed: usize,
    pub waited: Duration,
    pub unstored_replies: usize,
    pub store_close: Option<Refused>,
}
type Callback = Box<dyn FnOnce(Result<usize, Refused>) + Send>;
pub struct Started<E: Collection, D = Writer<<E as Collection>::Capability>> {
    pub engine: E,
    door: D,
    reports: mpsc::Receiver<Report<E::Capability>>,
    answers: mpsc::Sender<Report<E::Capability>>,
    pub outstanding: usize,
    pub refused: usize,
    frame: [u64; 20],
}
pub struct Closing<E: Collection, D = Writer<<E as Collection>::Capability>> {
    started: Started<E, D>,
    notify: Option<Callback>,
    closed: mpsc::Receiver<Result<usize, Refused>>,
}
pub enum CloseProgress<E: Collection, D = Writer<<E as Collection>::Capability>> {
    Closing(Closing<E, D>),
    Closed(Ended),
}
impl<E: Collection, D: Door<E::Capability>> Started<E, D> {
    pub(super) fn new(
        engine: E,
        door: D,
        reports: mpsc::Receiver<Report<E::Capability>>,
        answers: mpsc::Sender<Report<E::Capability>>,
    ) -> Self {
        Self {
            engine,
            door,
            reports,
            answers,
            outstanding: 0,
            refused: 0,
            frame: {
                let mut frame = [0; 20];
                frame[19] = u64::from(!cfg!(debug_assertions));
                frame
            },
        }
    }
    pub fn with_door<W: Door<E::Capability>>(self, f: impl FnOnce(D) -> W) -> Started<E, W> {
        Started {
            engine: self.engine,
            door: f(self.door),
            reports: self.reports,
            answers: self.answers,
            outstanding: self.outstanding,
            refused: self.refused,
            frame: self.frame,
        }
    }
    pub fn door(&self) -> &D {
        &self.door
    }
    pub fn answers(&self) -> mpsc::Sender<Report<E::Capability>> {
        self.answers.clone()
    }
    pub fn pump(&mut self) -> usize {
        self.drive(1, Duration::ZERO, |_, _, _| unreachable!());
        usize::try_from(self.frame[4]).unwrap()
    }
    pub fn post_released(&mut self) {
        self.drive(2, Duration::ZERO, |_, _, _| unreachable!());
    }
    pub fn end(&mut self, wait: Duration) -> Ended {
        self.drive(3, wait, |_, _, _| unreachable!()).unwrap()
    }
    pub fn hand(&mut self, capability: &E::Capability, reply: CollectionReply) {
        self.frame[1] = u64::try_from(self.refused).unwrap();
        self.deliver(capability, reply);
        self.refused = usize::try_from(self.frame[1]).unwrap();
    }
    fn deliver(&mut self, capability: &E::Capability, reply: CollectionReply) {
        let tag = match &reply {
            CollectionReply::Edited(EditDelivery::Answer(EditReply::Refused { .. })) => 1,
            CollectionReply::Replaced(Err(_)) => 2,
            CollectionReply::Paged(r) if r.is_err() => 3,
            _ => 0,
        };
        let verdict = self.engine.deliver_collection(capability, reply);
        match k::ost_hand(&mut self.frame, tag, verdict as u32).unwrap() {
            0 => {}
            97 => panic!("attempt to add with overflow"),
            _ => unreachable!("invalid delivery frame"),
        }
    }
    fn drive(
        &mut self,
        command: u32,
        wait: Duration,
        mut asynchronous: impl FnMut(&mut D, u32, &mut Option<Refused>) -> u64,
    ) -> Option<Ended> {
        self.frame[0] = u64::try_from(self.outstanding).unwrap();
        self.frame[1] = u64::try_from(self.refused).unwrap();
        let mut report = None;
        let mut batch = Vec::new().into_iter();
        let mut returned = None;
        let mut began: Option<Instant> = None;
        let mut waited = Duration::ZERO;
        let mut error = None;
        let mut step = k::ost_run(&mut self.frame, command, 0, 0, 0).unwrap();
        let answer = loop {
            let (mut a, mut b, mut c) = (0, 0, 0);
            self.outstanding = usize::try_from(self.frame[0]).unwrap();
            self.refused = usize::try_from(self.frame[1]).unwrap();
            match step {
                10 => self.door.pumped(),
                11 | 24 => {
                    report = match step {
                        11 => self.reports.try_recv().ok(),
                        _ => {
                            let deadline = deadline(began.unwrap(), wait);
                            self.reports
                                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                                .ok()
                        }
                    };
                    a = match report {
                        None => 0,
                        Some(Report::Answered(Answer::Origin { .. })) => 1,
                        _ => 2,
                    };
                }
                12 => {
                    let Some(Report::Answered(Answer::Origin { capability, reply })) =
                        report.take()
                    else {
                        unreachable!()
                    };
                    self.deliver(&capability, reply)
                }
                13 => {
                    batch = self.engine.take_collection_work().into_iter();
                    a = u64::try_from(batch.len()).unwrap()
                }
                14 => {
                    if let Err(not) = self.door.post(Posted::Origin(batch.next().unwrap())) {
                        let Posted::Origin(work) = &not.work else {
                            unreachable!()
                        };
                        a = match work.op {
                            CollectionOp::Open { .. } => 1,
                            CollectionOp::Read { .. } => 2,
                            CollectionOp::Edit(_) => 3,
                            CollectionOp::Replace { .. } => 4,
                            CollectionOp::CommitPage(_) => 5,
                        };
                        b = matches!(not.why, Refused::Ended) as u64;
                        c = cfg!(debug_assertions) as u64;
                        returned = Some(not);
                    }
                }
                15..=19 => {
                    let Posted::Origin(work) = returned.take().unwrap().work else {
                        unreachable!()
                    };
                    let recover = OriginRefusal::RecoveryRequired;
                    let reply = match step {
                        15 => CollectionReply::Opened(Err(recover)),
                        16 => CollectionReply::Read(Err(OriginRefusal::Store(
                            StoreWhy::RetryWhenAvailable,
                        ))),
                        17 => {
                            let CollectionOp::Edit(edit) = work.op else {
                                unreachable!()
                            };
                            CollectionReply::Edited(EditDelivery::Answer(EditReply::Refused {
                                op: edit.op,
                                why: recover,
                            }))
                        }
                        18 => CollectionReply::Replaced(Err(ReplaceRefusal::Port(recover))),
                        19 => CollectionReply::Paged(Box::new(Err(
                            exact_collection_door::PageRefused::Replace(ReplaceRefusal::Port(
                                recover,
                            )),
                        ))),
                        _ => unreachable!(),
                    };
                    self.deliver(&work.capability, reply)
                }
                20 | 27..=29 => a = asynchronous(&mut self.door, step, &mut error),
                21 => self.engine.close_served(),
                22 => {
                    a = u64::try_from(self.engine.rollbacks_owed()).unwrap();
                    b = u64::try_from(self.engine.unshown_refusals()).unwrap()
                }
                23 => began = Some(Instant::now()),
                25 => {
                    waited = match self.frame[12] {
                        0 => Duration::ZERO,
                        1 => began.unwrap().elapsed(),
                        2 => wait,
                        _ => unreachable!(),
                    };
                }
                30 => a = u64::try_from(self.engine.unstored_replies()).unwrap(),
                31 => a = u64::try_from(self.engine.unsaved()).unwrap(),
                32 => a = u64::try_from(self.engine.unconfirmed()).unwrap(),
                26 => {
                    error = self.door.close().err();
                    a = if error.is_some() { 2 } else { 1 }
                }
                40 | 43 => break None,
                41 => break Some(Ended::default()),
                42 => {
                    break Some(Ended {
                        unsaved: usize::try_from(self.frame[13]).unwrap(),
                        refused: usize::try_from(self.frame[14]).unwrap(),
                        unconfirmed: usize::try_from(self.frame[15]).unwrap(),
                        unstored_replies: usize::try_from(self.frame[16]).unwrap(),
                        waited,
                        store_close: match self.frame[17] {
                            1 => None,
                            2 => error,
                            3 => Some(Refused::Ended),
                            _ => unreachable!(),
                        },
                    })
                }
                96 => panic!("attempt to subtract with overflow"),
                97 => panic!("attempt to add with overflow"),
                98 => panic!("the writer gave back a post: {:?}", returned.unwrap()),
                _ => unreachable!("unexpected report"),
            }
            step = k::ost_run(&mut self.frame, step, a, b, c).unwrap();
        };
        answer
    }
}
impl<E: Collection, D: Door<E::Capability> + AsyncClose> Started<E, D> {
    pub fn begin_close(self, on_closed: impl FnOnce() + Send + 'static) -> Closing<E, D> {
        let (send, closed) = mpsc::channel();
        let notify: Callback = Box::new(move |result| {
            if k::ost_notify(send.send(result).is_ok()).unwrap() {
                on_closed()
            }
        });
        let mut closing = Closing {
            started: self,
            closed,
            notify: Some(notify),
        };
        closing.advance(4);
        closing
    }
}
impl<E: Collection, D: Door<E::Capability> + AsyncClose> Closing<E, D> {
    fn advance(&mut self, command: u32) -> Option<Ended> {
        self.started
            .drive(command, Duration::ZERO, |door, step, error| match step {
                20 => {
                    door.detach_on_drop();
                    0
                }
                27 => door.worker_ended() as u64,
                28 => {
                    door.begin_close(self.notify.take().unwrap());
                    0
                }
                29 => match self.closed.try_recv() {
                    Err(mpsc::TryRecvError::Empty) => 0,
                    Ok(Ok(_)) => 1,
                    Ok(Err(e)) => {
                        *error = Some(e);
                        2
                    }
                    Err(mpsc::TryRecvError::Disconnected) => 3,
                },
                _ => unreachable!(),
            })
    }
    pub fn pump(mut self) -> CloseProgress<E, D> {
        match self.advance(5) {
            None => CloseProgress::Closing(self),
            Some(e) => CloseProgress::Closed(e),
        }
    }
}
