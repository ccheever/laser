// Slots, links and scan state belong to the actor's K queue. Loan backing
// storage on demand and keep one opaque native payload per occupied slot.
struct Parked<T> {
    origin: Instant,
    q: k::SesLaunchQueue,
    rows: Vec<k::SesLaunchSlot>,
    payload: Vec<Option<T>>,
}

impl<T> Parked<T> {
    fn new(origin: Instant) -> Self {
        Self { origin, q: Default::default(), rows: vec![], payload: vec![] }
    }

    fn tick(&self, at: Instant) -> u64 {
        at.duration_since(self.origin).as_nanos().try_into().unwrap()
    }

    fn first_due(&self) -> Option<Instant> {
        let id = k::ses_launch_soonest(self.q, &self.rows).unwrap();
        id.checked_sub(1).map(|i| self.origin + Duration::from_nanos(self.rows[i as usize].due))
    }

    fn push(&mut self, seq: u64, by: Instant, payload: T) {
        let due = self.tick(by);
        let mut id = k::ses_launch_park(&mut self.q, &mut self.rows, seq, due).unwrap();
        if id == 0 {
            self.rows.push(Default::default());
            self.payload.push(None);
            id = k::ses_launch_park(&mut self.q, &mut self.rows, seq, due).unwrap();
        }
        assert!(self.payload[(id-1) as usize].replace(payload).is_none());
    }

    fn take(&mut self, id: u32) -> T {
        assert!(k::ses_launch_take(&mut self.q, &mut self.rows, id).unwrap());
        self.payload[(id-1) as usize].take().unwrap()
    }

    fn scan(&mut self, mut keep: impl FnMut(&mut k::SesLaunchSlot, &T) -> bool) {
        let mut id = self.q.head;
        while id != 0 {
            let i = (id-1) as usize;
            let next = self.rows[i].next;
            if !keep(&mut self.rows[i], self.payload[i].as_ref().unwrap()) {
                self.take(id);
            }
            id = next;
        }
    }

    fn pop(&mut self) -> Option<(u64,T)> {
        let id = self.q.head;
        let i = id.checked_sub(1)?;
        Some((self.rows[i as usize].seq, self.take(id)))
    }
}

struct Waiting {
    host: Option<String>,
    until: api::Until,
    tell: mpsc::Sender<Reply>,
}

struct Held {
    result: Result<api::Answer, Refused>,
    tell: mpsc::Sender<Reply>,
}
