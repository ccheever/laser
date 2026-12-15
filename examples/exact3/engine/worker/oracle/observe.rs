// Linked only into the scratch observer. Keep one file per worker so a
// measurement callback on the engine thread remains in admission order.
// Keep I/O out of the measured mailbox loop. The size covers the entire
// 1,000-call latency probe, including synchronous barriers and completions.
// Flush on stop and on every later row, even for a detached worker.
struct Trace {
    out: std::cell::RefCell<std::io::BufWriter<std::fs::File>>,
    closing: std::cell::Cell<bool>,
}
impl Trace {
    fn new(cap: usize, clock: bool) -> Self {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static ID: AtomicUsize = AtomicUsize::new(0);
        let name = std::thread::current()
            .name()
            .unwrap_or("host")
            .replace("::", "_");
        let file = format!(
            "{}/{}{}-{}",
            std::env::var("EW_TRACE").unwrap(),
            if cfg!(exact_host_appkit) { "appkit_" } else { "" },
            name,
            ID.fetch_add(1, Ordering::Relaxed)
        );
        let sink = std::fs::File::create(file).unwrap();
        let log = Self {
            out: std::cell::RefCell::new(std::io::BufWriter::with_capacity(2 << 20, sink)),
            closing: std::cell::Cell::new(false),
        };
        log.write(&[0, u64::try_from(cap).unwrap(), clock as u64, cfg!(exact_host_appkit) as u64]);
        log
    }
    fn write(&self, row: &[u64]) {
        use std::io::Write;
        let mut data = [0u8; 256];
        data[0] = u8::try_from(row.len()).unwrap();
        for (dst, v) in data[1..].chunks_exact_mut(8).zip(row) {
            dst.copy_from_slice(&v.to_le_bytes());
        }
        let mut out = self.out.borrow_mut();
        out.write_all(&data[..1 + row.len() * 8]).unwrap();
        if matches!(row[0], 29 | 32) {
            self.closing.set(true);
        }
        if self.closing.get() {
            out.flush().unwrap();
        }
    }
}
fn call_row<C>(call: &Call<C>, admission: &Admission) -> [u64; 10] {
    let mut x = [0; 10];
    x[0] = match call {
        Call::Post(event, _) | Call::ReservedScrollEnd(event, _) => {
            if let Event::Observed { record: r, .. } = event {
                x[1..8].copy_from_slice(&[
                    r.kind as _,
                    r.phase as _,
                    r.session,
                    r.generation as _,
                    r.node as _,
                    r.node_generation as _,
                    r.revision,
                ]);
            }
            match admission {
                Admission::Ordinary => 1,
                Admission::ReserveSettlement => 2,
                Admission::CoalesceScroll => 3,
                Admission::ReserveOrWake => 4,
                _ => unreachable!(),
            }
        }
        Call::Deliver(..) => 5,
        Call::Window(WindowEvent::Page { .. }) => 6,
        Call::Window(WindowEvent::PresentedDialogs(..)) => 7,
        #[cfg(exact_host_appkit)]
        Call::Window(WindowEvent::TextScale(..)) => 8,
        Call::Window(WindowEvent::Owner(..)) => 9,
        Call::Window(WindowEvent::ResizeWithInsets(..)) => 10,
        Call::Resize(..) => 11,
        Call::Acknowledge(..) => 12,
        Call::Refuse(..) => 13,
        Call::Open(..) => 14,
        Call::Sync(..) => 15,
        Call::Turns(..) => 16,
    };
    x
}
impl<C> State<C> {
    fn log_step(&self, args: &[u64], status: u64, first: u64, second: u64) {
        let p = &self.published;
        let mut row = [0; 30];
        row[..args.len()].copy_from_slice(args);
        row[10..].copy_from_slice(&[
            status,
            first,
            second,
            u64::try_from(self.capacity).unwrap(),
            u64::try_from(self.queue.len()).unwrap(),
            u64::try_from(self.reserved_ends).unwrap(),
            self.next,
            self.active.unwrap_or(0),
            self.in_turn as _,
            self.stopping as _,
            self.notified as _,
            self.pending_revision as _,
            self.waiting_to_deliver as _,
            match p.revision {
                Ok(None) => 0,
                Ok(Some(_)) => 1,
                Err(_) => 2,
            },
            p.revision_through,
            u64::try_from(p.work.len()).unwrap(),
            u64::try_from(p.cancelled.len()).unwrap(),
            u64::try_from(p.notifications.len()).unwrap(),
            self.url.is_some() as _,
            self.seed as u64,
        ]);
        self.trace.write(&row);
    }
}
