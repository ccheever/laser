#[derive(Default)]
struct Queue {
    state: [u64; 2],
    rows: Vec<u64>,
    payloads: Vec<Completion>,
}
pub(crate) struct Inbox {
    queue: Mutex<Queue>,
    wake: Arc<dyn Fn() + Send + Sync>,
}
impl Inbox {
    pub(crate) fn new(wake: Arc<dyn Fn() + Send + Sync>) -> Arc<Self> {
        Arc::new(Self {
            queue: Mutex::default(),
            wake,
        })
    }
    fn lock(&self) -> std::sync::MutexGuard<'_, Queue> {
        self.queue.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub(crate) fn owe(&self) {
        crate::k::ao_inbox(&mut self.lock().state, 1).unwrap();
    }
    pub(crate) fn outstanding(&self) -> usize {
        crate::k::ao_inbox(&mut self.lock().state, 0).unwrap() as usize
    }
    pub(crate) fn push(&self, completion: Completion) {
        {
            let (kind, id) = match &completion {
                Completion::Authorized(..) => (1, 0),
                Completion::Exchanged(id, ..) => (2, *id),
                Completion::Refreshed(id, ..) => (3, *id),
                Completion::Answered(id, ..) => (4, *id),
                Completion::Unsent(id) => (5, *id),
            };
            let mut q = self.lock();
            let Queue {
                state,
                rows,
                payloads,
            } = &mut *q;
            rows.resize(rows.len() + 2, 0);
            let slot = crate::k::ao_land(state, rows, kind, id).unwrap();
            assert_eq!(slot as usize, payloads.len() + 1);
            payloads.push(completion);
        }
        self.wake();
    }
    pub(crate) fn take(&self) -> (Vec<u64>, Vec<Completion>) {
        let mut q = self.lock();
        let n = crate::k::ao_inbox(&mut q.state, 3).unwrap();
        assert_eq!(n as usize, q.payloads.len());
        (std::mem::take(&mut q.rows), std::mem::take(&mut q.payloads))
    }
    pub(crate) fn wake(&self) {
        (self.wake)()
    }
}
#[derive(Default)]
pub(crate) struct ExchangeGate {
    state: Mutex<[u32; 1]>,
}
impl ExchangeGate {
    pub(crate) fn cancel(&self) -> bool {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        crate::k::ao_gate(&mut *state, true).unwrap()
    }
}
fn token(field: u32) -> String {
    let mut buf = [0; 64];
    let n = crate::k::ao_token(field, &mut buf).unwrap();
    String::from_utf8(buf[..n as usize].to_vec()).unwrap()
}
