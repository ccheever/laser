// Run the original callback registrations against a deferred event source.
// The two closures outlive callbacks() and observe their captured generation.
mod callback_probe {
    use crate::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[derive(Default)]
    struct Events {
        lost: Option<Box<dyn Fn((), ())>>,
        error: Option<Arc<dyn Fn(String)>>,
    }
    impl Events {
        fn set_device_lost_callback(&mut self, f: impl Fn((), ()) + 'static) {
            self.lost = Some(Box::new(f));
        }
        fn on_uncaptured_error(&mut self, f: Arc<dyn Fn(String)>) {
            self.error = Some(f);
        }
    }
    struct Table { generation: u32 }
    struct Session {
        raw: Events,
        table: Table,
        tx: ReplySender,
        loss_signal: Arc<AtomicBool>,
    }
    impl Session {
        // CALLBACK_REGISTRATION
    }
    pub fn observe() -> (u64, u32, String, bool, u64, u32, u32, bool) {
        let (tx, rx) = mpsc::channel();
        let mut session = Session {
            raw: Events::default(),
            table: Table { generation: 37 },
            tx: ReplySender { tx, unread: Arc::default() },
            loss_signal: Arc::default(),
        };
        session.callbacks();
        session.table.generation += 1;
        session.raw.error.unwrap()("失敗".into());
        let error = rx.try_recv().unwrap();
        let ReplyBody::Fault { command_index: None, reason } = error.body else { panic!() };
        let initial = session.loss_signal.load(Ordering::Relaxed);
        session.raw.lost.unwrap()((), ());
        let loss = rx.try_recv().unwrap();
        let ReplyBody::DeviceLost { generation } = loss.body else { panic!() };
        assert!(rx.try_recv().is_err());
        (error.submission.0, error.generation, reason, initial, loss.submission.0,
            loss.generation, generation, session.loss_signal.load(Ordering::Relaxed))
    }
}
