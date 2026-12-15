use std::{
    io,
    sync::{Arc, Mutex, mpsc},
    thread::{self, JoinHandle, Thread},
    time::Instant,
};

pub(super) struct ThreadJoin {
    state: [u32; 2],
    thread: Option<JoinHandle<()>>,
    receipt: Option<mpsc::Receiver<thread::Result<()>>>,
}

impl ThreadJoin {
    pub fn new(handle: JoinHandle<()>) -> Self {
        Self {
            state: [0; 2],
            thread: Some(handle),
            receipt: None,
        }
    }
    fn step(&mut self, event: u32, timed: bool) -> u32 {
        worker_bridge::gv_join_step(&mut self.state, event, timed.into()).unwrap()
    }
    #[cfg(all(test, feature = "surface-tests"))]
    pub fn refuse_spawn(&mut self) {
        assert!(self.step(0, false) == 0, "join helper has already started");
    }
    pub fn collect(
        &mut self,
        until: Option<Instant>,
        notify: Option<Thread>,
    ) -> io::Result<Option<thread::Result<()>>> {
        let mut action = self.step(1, until.is_some());
        let mut reply = None;
        let mut failure = None;
        let mut wake = notify;
        loop {
            action = match action {
                1 => {
                    reply = Some(self.thread.take().unwrap().join());
                    self.step(4, false)
                }
                2 => {
                    let owned = Arc::new(Mutex::new(self.thread.take()));
                    let joining = owned.clone();
                    let (send, receive) = mpsc::channel();
                    let target = wake.take();
                    match thread::Builder::new()
                        .name("Vulkan worker join".into())
                        .spawn(move || {
                            let handle = joining.lock().unwrap().take().unwrap();
                            let _ = send.send(handle.join());
                            if let Some(thread) = target {
                                thread.unpark();
                            }
                        }) {
                        Ok(_) => {
                            self.receipt = Some(receive);
                            self.step(2, true)
                        }
                        Err(error) => {
                            failure = Some((error, owned));
                            self.step(3, true)
                        }
                    }
                }
                3 => {
                    let wait = until.unwrap().saturating_duration_since(Instant::now());
                    match self.receipt.as_ref().unwrap().recv_timeout(wait) {
                        Ok(done) => {
                            reply = Some(done);
                            self.step(4, true)
                        }
                        Err(mpsc::RecvTimeoutError::Timeout) => self.step(5, true),
                        Err(mpsc::RecvTimeoutError::Disconnected) => self.step(6, true),
                    }
                }
                4 => match self.receipt.as_ref().unwrap().recv() {
                    Ok(done) => {
                        reply = Some(done);
                        self.step(4, false)
                    }
                    Err(e) => {
                        assert_eq!(self.step(6, false), 12);
                        return Err(io::Error::other(e));
                    }
                },
                5 => return Err(io::Error::other("join helper spawn refused")),
                6 => return Ok(reply),
                7 => return Ok(None),
                8 => {
                    let (error, owned) = failure.unwrap();
                    self.thread = owned.lock().unwrap().take();
                    return Err(error);
                }
                9 => return Err(io::Error::other("join helper ended without a result")),
                _ => panic!("invalid join transition"),
            };
        }
    }
}
