use ses_bindings::*;
// These conversions describe the ABI only. There is no Rust sent table.
pub(crate) trait CarrierValue: Sized {
    fn fields(&self) -> [u64; 5];
    fn from_fields(row: [u64; 5]) -> Self;
}

impl CarrierValue for CapabilityInfo {
    fn fields(&self) -> [u64; 5] {
        let kind = match self.kind {
            Kind::OneShot => 0,
            Kind::Subscription => 1,
            Kind::Durable(Recovery::Idempotent) => 2,
            Kind::Durable(Recovery::Unknown) => 3,
        };
        [self.session, self.generation, self.owner, kind, self.ticket]
    }
    fn from_fields([session, generation, owner, tag, ticket]: [u64; 5]) -> Self {
        let kind = match tag {
            0 => Kind::OneShot,
            1 => Kind::Subscription,
            2 => Kind::Durable(Recovery::Idempotent),
            3 => Kind::Durable(Recovery::Unknown),
            _ => unreachable!(),
        };
        Self {
            session,
            generation,
            owner,
            kind,
            ticket,
        }
    }
}

impl CarrierValue for (u64, Ticket) {
    fn fields(&self) -> [u64; 5] {
        [self.0, 0, 0, 0, self.1]
    }
    fn from_fields(row: [u64; 5]) -> Self {
        (row[0], row[4])
    }
}

impl Wake {
    fn store<C: CarrierValue>(&mut self, slot: u32, cap: &C, source: &str) {
        loop {
            match ses_carrier_save(&mut self.h, slot, &cap.fields(), source.as_bytes()).unwrap() {
                1 => break,
                3 => self.grow(),
                _ => unreachable!(),
            }
        }
    }
    fn extract<C: CarrierValue>(&mut self, slot: u32, text: bool) -> (C, String) {
        let mut buf = Vec::new();
        let mut row = [0; 5];
        loop {
            match ses_carrier_take(&mut self.h, slot, &mut row, text, &mut buf).unwrap() {
                0 => unreachable!(),
                1 => return (C::from_fields(row), String::from_utf8(buf).unwrap()),
                n => buf.resize((n - 1).try_into().unwrap(), 0),
            }
        }
    }
}

pub(crate) struct Carried<C> {
    launch: SesLaunch,
    sender: SesPost,
    binding: SesCarrying,
    payload: Result<Starts, String>,
    running: Option<Running>,
    #[cfg(debug_assertions)]
    starts_seen: CarrierStarts,
    inbox: Arc<Inbox>,
    marker: std::marker::PhantomData<C>,
    failure: Option<String>,
    #[cfg(test)]
    work: tests::Work,
    // The original test hook requires a BTreeMap for its seeded scan.
    #[cfg(test)]
    probe: BTreeMap<Ticket, ()>,
}

fn message(tag: u32, source: &str, why: &str, status: &str) -> String {
    let mut bytes = Vec::new();
    loop {
        let n = ses_carrier_message(
            tag,
            source.as_bytes(),
            why.as_bytes(),
            status.as_bytes(),
            &mut bytes,
        )
        .unwrap();
        assert!(n < u64::MAX);
        if n as usize <= bytes.len() {
            bytes.truncate(n as usize);
            return String::from_utf8(bytes).unwrap();
        }
        bytes.resize(n.try_into().unwrap(), 0);
    }
}

pub(crate) fn failed(source: &str, why: &str) -> Reply {
    Reply::Called(Err(CallFailure {
        kind: CallFailureKind::Unavailable,
        message: message(0, source, why, ""),
    }))
}

fn save<T>(pool: &mut Vec<Option<T>>, index: u32, value: T) {
    let i = (index / 4) as usize;
    if pool.len() <= i {
        pool.resize_with(i + 1, || None);
    }
    assert!(pool[i].replace(value).is_none());
}

fn take<T>(pool: &mut [Option<T>], index: u32) -> T {
    pool[(index / 4) as usize].take().unwrap()
}

impl<C: CarrierValue> Carried<C> {
    pub fn new(starts: Result<Starts, String>, starts_seen: CarrierStarts) -> Self {
        #[cfg(not(debug_assertions))]
        let _ = starts_seen;
        let binding = ses_carrier_supplied(starts.is_ok()).unwrap();
        Self {
            sender: ses_carrier_sender(false, 1).unwrap(),
            launch: ses_carrier_factory(&binding).unwrap(),
            binding,
            payload: starts,
            running: None,
            #[cfg(debug_assertions)]
            starts_seen,
            inbox: Arc::default(),
            marker: std::marker::PhantomData,
            failure: None,
            #[cfg(test)]
            work: tests::Work::default(),
            #[cfg(test)]
            probe: BTreeMap::new(),
        }
    }

    pub fn ask(
        &mut self,
        key: u64,
        capability: C,
        source: String,
        args: Vec<u8>,
    ) -> Vec<Delivery<C>> {
        #[cfg(test)]
        self.work.lookup(&self.probe);
        loop {
            let mut w = self.inbox.lock();
            match ses_carrier_dispatch(&mut w.h, &self.launch, key).unwrap() {
                0 => return vec![],
                1 => {
                    let action = ses_carrier_command(&mut self.launch, &w.h).unwrap();
                    let epoch = self.launch.epoch;
                    drop(w);
                    let inbox = self.inbox.clone();
                    let start = match (action, self.launch.factory, &self.payload) {
                        (2, 1, Ok(factory)) => factory,
                        _ => unreachable!(),
                    };
                    let result = Carrier::start(start(), move |heard| inbox.put(epoch, heard));
                    assert!(ses_carrier_spawned(
                        &mut self.inbox.lock().h,
                        &mut self.launch,
                        epoch,
                        result.is_ok()
                    )
                    .unwrap());
                    #[cfg(debug_assertions)]
                    if let Some(cell) = &self.starts_seen.count {
                        let committed =
                            ses_carrier_observe(&mut cell.lock().unwrap(), result.is_ok()).unwrap();
                        assert_eq!(committed, result.is_ok());
                    }
                    match result {
                        Ok(process) => self.running = Some(Running::Process(process)),
                        Err(why) => return vec![(capability, failed(&source, &why))],
                    }
                    #[cfg(test)]
                    self.work.start();
                }
                2 => {
                    return vec![(
                        capability,
                        match (self.binding.result, &self.payload) {
                            (1, Err(why)) => failed(&source, why),
                            _ => unreachable!(),
                        },
                    )]
                }
                3 => w.grow(),
                4..=15 => unreachable!("concurrent actor"),
                slot => {
                    w.store(slot, &capability, &source);
                    let op = ses_carrier_post(&mut self.sender, &w.h, slot, 1, 1, key).unwrap();
                    let current = self.sender.current;
                    assert_eq!(
                        (op, current.source, current.args, current.saved),
                        (1, 1, 1, slot)
                    );
                    drop(w);
                    #[cfg(test)]
                    {
                        self.probe.insert(key, ());
                        self.work.change_and_send();
                    }
                    let ask = Asked {
                        key: current.ticket,
                        source,
                        args,
                    };
                    match (self.sender.kind, self.running.as_mut()) {
                        (0, Some(Running::Process(process))) => drop(process.ask(&ask)),
                        (1, Some(Running::Module(send))) => send(ask),
                        _ => unreachable!(),
                    }
                    assert!(ses_carrier_posted(&mut self.sender, current.epoch, key).unwrap());
                    return vec![];
                }
            }
        }
    }

    fn heard(&mut self, heard: Heard) -> Vec<Delivery<C>> {
        let (tag, key) = kind(&heard);
        let mut guard = self.inbox.lock();
        let effect = ses_carrier_heard(&mut guard.h, tag, key).unwrap();
        let answer = if effect >= 16 {
            Some(guard.extract::<C>(effect, false).0)
        } else {
            None
        };
        drop(guard);
        match (effect, heard) {
            (0, _) => vec![],
            (_, Heard::Answered(a)) => {
                #[cfg(test)]
                {
                    self.probe.remove(&key);
                    self.work.remove();
                }
                vec![(answer.unwrap(), a.reply)]
            }
            (1 | 2, Heard::WriteFailed(why)) => {
                self.failure = Some(why);
                if effect == 2 {
                    let Some(Running::Process(p)) = self.running.as_mut() else {
                        unreachable!()
                    };
                    p.interrupt();
                }
                vec![]
            }
            (4..=7, Heard::Ended(reason)) => {
                let mut why = if effect & 2 != 0 {
                    self.failure.take().unwrap()
                } else {
                    reason
                };
                let running = self.running.take();
                if effect & 1 != 0 {
                    let Some(Running::Process(p)) = running else {
                        unreachable!()
                    };
                    why = message(1, "", &why, &p.end());
                }
                let mut result = Vec::new();
                let mut w = self.inbox.lock();
                loop {
                    let slot = ses_carrier_loss(&mut w.h).unwrap();
                    if slot == 0 {
                        break;
                    }
                    let (cap, source) = w.extract::<C>(slot, true);
                    result.push((cap, failed(&source, &why)));
                }
                #[cfg(test)]
                {
                    self.probe.clear();
                    self.work.visit(result.len());
                }
                result
            }
            _ => unreachable!(),
        }
    }

    pub fn set_wake(&self, tell: Option<HostWake>) {
        let mut w = self.inbox.lock();
        w.transition(0, tell.is_some());
        w.tell = tell;
    }
    pub fn begin_pump(&self, notified: bool) {
        self.inbox.lock().transition(1, notified);
    }
    pub fn arm(&self, ready: bool) {
        let tell = self.inbox.lock().transition(2, ready);
        if let Some(tell) = tell {
            tell();
        }
    }
    pub fn receive(&mut self, within: Duration) -> Vec<Delivery<C>> {
        let started = Instant::now();
        while let Some(heard) = self.inbox.next(within.saturating_sub(started.elapsed())) {
            let replies = self.heard(heard);
            if !ses_carrier_continue(!replies.is_empty(), started.elapsed() >= within).unwrap() {
                return replies;
            }
        }
        vec![]
    }
}

#[derive(Default)]
struct Inbox {
    wake: Mutex<Wake>,
    available: Condvar,
}

struct Wake {
    h: Vec<u64>,
    flags: u32,
    tell: Option<HostWake>,
    payloads: Vec<Option<(SesNotice, Heard)>>,
    #[cfg(test)]
    admit_unmatched: bool,
    #[cfg(test)]
    ended: bool,
    #[cfg(test)]
    notices: NoticeCount,
}

#[cfg(test)]
struct NoticeCount(usize);
#[cfg(test)]
impl NoticeCount {
    fn len(&self) -> usize {
        self.0
    }
    fn is_empty(&self) -> bool {
        self.0 == 0
    }
}

impl Default for Wake {
    fn default() -> Self {
        let mut h = vec![0; 16];
        assert!(ses_carrier_new(&mut h, false).unwrap());
        Self {
            h,
            flags: 0,
            tell: None,
            payloads: Vec::new(),
            #[cfg(test)]
            admit_unmatched: false,
            #[cfg(test)]
            ended: false,
            #[cfg(test)]
            notices: NoticeCount(0),
        }
    }
}

impl Wake {
    fn release(&mut self, slot: u32) -> Heard {
        let (mut notice, heard) = take(&mut self.payloads, slot);
        let (tag, ticket) = kind(&heard);
        let mut payload = [0];
        let action = ses_carrier_unbind(&mut notice, &self.h, ticket, &mut payload).unwrap();
        assert_eq!((action, payload[0]), (tag + 1, slot));
        heard
    }
    fn transition(&mut self, op: u32, signal: bool) -> Option<HostWake> {
        self.flags = ses_carrier_wake(self.flags, op, signal, self.h[6] != 0).unwrap();
        if self.flags & 16 != 0 {
            self.tell.clone()
        } else {
            None
        }
    }
    fn grow(&mut self) {
        let n = ses_carrier_grow(self.h.len().try_into().unwrap()).unwrap();
        assert!(n as usize > self.h.len());
        self.h.resize(n as usize, 0);
    }
    fn observe(&mut self) {
        #[cfg(test)]
        {
            self.ended = self.h[7] != 0;
            self.notices = NoticeCount(self.h[6] as usize);
        }
    }
}

fn kind(heard: &Heard) -> (u32, u64) {
    match heard {
        Heard::Answered(a) => (0, a.key),
        Heard::WriteFailed(_) => (1, 0),
        Heard::Ended(_) => (2, 0),
    }
}

impl Inbox {
    fn lock(&self) -> std::sync::MutexGuard<'_, Wake> {
        self.wake.lock().expect("carrier wake")
    }
    fn put(&self, generation: u64, heard: Heard) {
        let (tag, key) = kind(&heard);
        let mut w = self.lock();
        loop {
            let slot = match tag {
                // Rust's seeded admit returns before looking up the ticket.
                #[cfg(test)]
                0 if w.admit_unmatched => ses_test_carrier_unmatched(&mut w.h, generation),
                _ => ses_carrier_put(&mut w.h, generation, tag, key),
            }
            .unwrap();
            match slot {
                0 => return,
                3 => w.grow(),
                _ => {
                    let notice = ses_carrier_bind(generation, key, tag, slot).unwrap();
                    assert_eq!(notice.payload, slot);
                    save(&mut w.payloads, notice.payload, (notice, heard));
                    w.observe();
                    self.available.notify_one();
                    let tell = w.transition(3, false);
                    drop(w);
                    if let Some(tell) = tell {
                        tell();
                    }
                    return;
                }
            }
        }
    }
    fn next(&self, within: Duration) -> Option<Heard> {
        let mut w = self.lock();
        let mut slot = ses_carrier_receive(&mut w.h, !within.is_zero()).unwrap();
        if slot == 1 {
            w = self
                .available
                .wait_timeout_while(w, within, |w| w.h[6] == 0)
                .expect("carrier wake")
                .0;
            slot = ses_carrier_receive(&mut w.h, false).unwrap();
        }
        w.observe();
        (slot != 0).then(|| w.release(slot))
    }
}
