// The generated binding is the only module using unsafe code.
#[allow(unsafe_code, unused_imports)]
mod k;

type Request = [u64; 10];
type Output = [u64; 7];
fn request(op: u64) -> Request {
    let mut x = [0; 10];
    x[0] = op;
    x
}
fn dispatch(stage: u32, answer: u32) -> u32 {
    k::ew_dispatch(stage, answer).unwrap()
}
fn verdict(code: u32) -> Verdict {
    Verdict::ALL[code as usize]
}

struct Queue<C> {
    words: Vec<u64>,
    slots: Vec<Option<(Sequence, Call<C>)>>,
}

// Private inspection and mutation surface used by the unchanged Rust tests.
#[cfg(test)]
impl<C> Queue<C> {
    fn len(&self) -> usize {
        self.words[1] as usize
    }
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn slot(&self, index: usize) -> usize {
        let mut slot = self.words[16] as usize;
        for _ in 0..index {
            slot = self.words[32 + (slot - 1) * 11] as usize;
        }
        slot
    }
    fn swap(&mut self, a: usize, b: usize) {
        let (a, b) = (self.slot(a), self.slot(b));
        self.slots.swap(a, b);
        for i in 1..11 {
            self.words
                .swap(32 + (a - 1) * 11 + i, 32 + (b - 1) * 11 + i);
        }
    }
}
#[cfg(test)]
impl<C> std::ops::Index<usize> for Queue<C> {
    type Output = (Sequence, Call<C>);
    fn index(&self, index: usize) -> &Self::Output {
        self.slots[self.slot(index)].as_ref().unwrap()
    }
}

struct State<C> {
    queue: Queue<C>,
    published: Published<C>,
    url: Option<String>,
    #[cfg(test)]
    seed: tests::Seed,
    #[cfg(test)]
    active: Option<u64>,
    #[cfg(test)]
    notified: bool,
}
impl<C> State<C> {
    fn step(&mut self, x: Request) -> (u32, Output) {
        let q = &mut self.queue;
        let mut y = [0; 7];
        loop {
            #[cfg(test)]
            let cap = q.words[0];
            #[cfg(test)]
            if self.seed == tests::Seed::Unbounded && !matches!(x[0], 0 | 15 | 16) {
                q.words[0] = u64::MAX;
            }
            let status = k::ew_step(&mut q.words, &x, &mut y).unwrap();
            #[cfg(test)]
            {
                if self.seed == tests::Seed::Unbounded {
                    q.words[0] = cap;
                }
                self.active = (q.words[4] != 0).then_some(q.words[4]);
                self.notified = q.words[7] != 0;
            }
            if status != 34 {
                return (status, y);
            }
            q.words.resize(y[1] as usize, 0);
            q.slots.resize_with(y[0] as usize + 1, || None);
        }
    }
    fn store(&mut self, y: Output, call: Call<C>) {
        self.queue.slots[y[0] as usize] = Some((y[1], call));
        #[cfg(test)]
        tests::after_enqueue(self);
    }
    fn publish_terminal(&mut self, panic: bool) -> (bool, Vec<Call<C>>) {
        let mut x = request(30);
        x[1] = panic as u64;
        let mut unrun = vec![];
        let mut release = vec![];
        loop {
            let (action, y) = self.step(x);
            match action {
                40 => {
                    if y[0] != 0 {
                        release.push(self.queue.slots[y[0] as usize].take().unwrap().1);
                    }
                    if y[4] != 0 {
                        unrun.push(y[1]);
                    }
                }
                0 if y[2] == 3 => {
                    self.published.notifications.push(Notification::Stopped {
                        unrun,
                        panicked: y[3] != 0,
                    });
                    return (y[0] != 0, release);
                }
                _ => unreachable!(),
            }
        }
    }
}

impl<C> Mailbox<C> {
    pub fn request_revision(&self) {
        let mut s = self.shared.state.lock().unwrap();
        if s.step(request(21)).1[0] != 0 {
            self.shared.ready.notify_one();
        }
    }
    pub fn is_settled(&self) -> bool {
        self.shared.state.lock().unwrap().step(request(22)).1[0] != 0
    }
    pub fn url(&self) -> Option<String> {
        let mut s = self.shared.state.lock().unwrap();
        (s.step(request(28)).1[0] != 0).then(|| s.url.as_ref().unwrap().clone())
    }
    fn read(&self, op: u64) -> Published<C> {
        let mut s = self.shared.state.lock().unwrap();
        let (_, y) = s.step(request(op));
        let mut result = Published::default();
        if y[1] != 0 {
            result.revision = std::mem::replace(&mut s.published.revision, Ok(None));
        }
        result.revision_through = y[2];
        if y[3] != 0 {
            result.work = std::mem::take(&mut s.published.work);
        }
        if y[4] != 0 {
            result.cancelled = std::mem::take(&mut s.published.cancelled);
        }
        if y[5] != 0 {
            result.notifications = std::mem::take(&mut s.published.notifications);
        }
        #[cfg(test)]
        if op == 23 {
            tests::after_drain(&mut s);
            s.queue.words[7] = s.notified as u64;
        }
        if y[0] != 0 {
            self.shared.ready.notify_one();
        }
        result
    }
    pub fn drain(&self) -> Published<C> {
        self.read(23)
    }
    pub fn take_revision(&self) -> Result<Option<Revision>, String> {
        self.read(24).revision
    }
    pub fn take_requests(&self) -> (Vec<Work<C>>, Vec<Ticket>) {
        let p = self.read(25);
        (p.work, p.cancelled)
    }
    pub fn take_work(&self) -> Vec<Work<C>> {
        self.read(26).work
    }
    pub fn take_cancelled(&self) -> Vec<Ticket> {
        self.read(27).cancelled
    }
}

enum Completion {
    Quiet,
    Opened(Result<String, Refusal>),
    Verdict(Verdict),
}
fn publish<E: Engine>(
    shared: &Shared<E::Capability>,
    e: &mut E,
    completion: Completion,
    wake: &impl Fn(),
    output: &impl Fn(&mut E) -> bool,
) {
    let (_, take) = shared.state.lock().unwrap().step(request(19));
    let mut revision = Ok(None);
    let mut work = vec![];
    let mut cancelled = vec![];
    let mut x = request(20);
    let mut url = None;
    let mut effect = 0;
    loop {
        effect = k::ew_effect(effect, take[0] as u32).unwrap();
        match effect {
            1 => revision = e.take_revision(),
            2 => work = e.take_work(),
            3 => cancelled = e.take_cancelled(),
            4 => x[4] = output(e) as u64,
            5 => url = Some(e.url()),
            0 => break,
            _ => unreachable!(),
        }
    }
    x[1] = match revision {
        Ok(None) => 0,
        Ok(Some(_)) => 1,
        Err(_) => 2,
    };
    x[2] = work.len() as _;
    x[3] = cancelled.len() as _;
    let mut s = shared.state.lock().unwrap();
    if let Completion::Verdict(v) = completion {
        x[5] = v as _;
        #[cfg(test)]
        {
            let note = Notification::Verdict {
                sequence: s.active.unwrap(),
                verdict: v,
            };
            if tests::quiet_delay(s.seed, Some(&note)) {
                x[5] = 0;
            }
            if tests::wake_on_acceptance(s.seed, Some(&note)) {
                x[4] = 1;
            }
        }
    }
    #[cfg(test)]
    if s.seed == tests::Seed::PerItem {
        s.queue.words[7] = 0;
    }
    let (_, y) = s.step(x);
    s.url = url;
    let p = &mut s.published;
    if y[4] != 0 {
        p.revision = revision;
        p.revision_through = y[3];
    }
    if y[5] != 0 {
        p.work.extend(work);
    }
    if y[6] != 0 {
        p.cancelled.extend(cancelled);
    }
    let sequence = y[1];
    match (y[2], completion) {
        (0, Completion::Quiet) => (),
        (1, Completion::Verdict(verdict)) => p
            .notifications
            .push(Notification::Verdict { sequence, verdict }),
        (2, Completion::Opened(result)) => p
            .notifications
            .push(Notification::Opened { sequence, result }),
        _ => unreachable!(),
    }
    drop(s);
    if y[0] != 0 {
        wake();
    }
}

impl<C> Default for Published<C> {
    fn default() -> Self {
        let mut fields = [u64::MAX; 5];
        k::ew_empty(&mut fields).unwrap();
        Self {
            revision: match fields[0] { 0 => Ok(None), _ => unreachable!() },
            revision_through: fields[1],
            work: Vec::with_capacity(fields[2] as usize),
            cancelled: Vec::with_capacity(fields[3] as usize),
            notifications: Vec::with_capacity(fields[4] as usize),
        }
    }
}
