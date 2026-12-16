
// Run the real inbox without waiting for store traffic. The launch thread
// owns the inbox while it consumes a read and offers an accepted report.
#[cfg(test)]
mod pw_consumer {
    use super::*;
    use exact_collection_door::CollectionWork;
    use std::sync::mpsc;

    pub(super) static JOINS: AtomicU8 = AtomicU8::new(0);

    #[test]
    fn ended() {
        let mut worker = Worker::<u32>::start_serving(
            std::env::temp_dir(), |_, _| {}, |_| Ok(()), || {},
        ).unwrap();
        worker.thread.take().unwrap().join().unwrap();
        assert!(worker.worker_ended());
    }

    struct Pull(Vec<u32>);
    impl Serve for Pull {
        type Work = Posted<u32>;
        fn epoch(&self) -> Epoch { 1 }
        fn accepts(&self, _: SlotKind) -> bool { true }
        fn post(&mut self, Posted::Origin(work): Posted<u32>) -> Option<Answer<u32>> {
            self.0.push(work.capability);
            None
        }
        fn step(&mut self) -> Served<Answer<u32>> { Served::Waiting }
        fn unanswered(&self) -> usize { self.0.len() }
        fn close(self) -> Result<(), Refused> { Ok(()) }
    }

    #[test]
    fn transfer() {
        let (ack, done) = mpsc::channel();
        let wakes = Arc::new(AtomicU8::new(0));
        let indicator = wakes.clone();
        let worker = Worker::<u32>::start_serving(
            std::env::temp_dir(),
            move |_, run| {
                let mut pull = Pull(Vec::new());
                let state = run.inbox.lock();
                run.inbox.report(state, ServedReport::Launched(Ok(1)), run.callbacks);
                let mut state = run.inbox.lock();
                state.place(SlotKind::Read, Posted::Origin(CollectionWork {
                    capability: 7, op: crate::worker_tests::read(1),
                }));
                drop(state);
                assert!(run.inbox.take(Wait::Rest, &mut pull, run.callbacks));
                assert_eq!(pull.0, [7]);
                let state = run.inbox.lock();
                assert!(matches!(state.slots[SlotKind::Read as usize], Slot::Free));
                assert!(!state.occupied());
                ack.send(()).unwrap();
            },
            |_| Ok(()),
            move || { indicator.fetch_add(1, Ordering::SeqCst); },
        ).unwrap();
        done.recv_timeout(Duration::from_secs(30)).unwrap();
        assert_eq!(wakes.load(Ordering::SeqCst), 1);
        assert_eq!(worker.inbox.wake.load(Ordering::Acquire), UNPUMPED);
        drop(worker);
        assert_eq!(JOINS.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn rest_after_waiting() {
        // Exactly two calls. The second reports how often the host rested.
        struct Waiting<'a>(&'a Inbox<Posted<u32>>, mpsc::Sender<usize>, bool);
        impl Serve for Waiting<'_> {
            type Work = Posted<u32>;
            fn epoch(&self) -> Epoch { 1 }
            fn accepts(&self, _: SlotKind) -> bool { true }
            fn post(&mut self, _: Posted<u32>) -> Option<Answer<u32>> { unreachable!() }
            fn step(&mut self) -> Served<Answer<u32>> {
                if self.2 {
                    self.2 = false;
                    return Served::Waiting;
                }
                self.1.send(self.0.lock().rests).unwrap();
                Served::Idle
            }
            fn unanswered(&self) -> usize { 0 }
            fn close(self) -> Result<(), Refused> { Ok(()) }
        }
        let (tx, rx) = mpsc::channel();
        let worker = Worker::<u32>::start_serving(
            std::env::temp_dir(),
            move |_, run| {
                let inbox = run.inbox;
                run.serve(Ok(Waiting(inbox, tx, true)));
            },
            |_| Ok(()), || {},
        ).unwrap();
        assert_eq!(rx.recv_timeout(Duration::from_secs(30)).unwrap(), 1);
        assert_eq!(worker.close(), Ok(0));
    }
}
