// The original tests inspect and deliberately corrupt these private fields.
// Serialize them under the same mutex for each call into the K owner.
impl State {
    fn loan(&self) -> [u64; 40] {
        let p = self.pending;
        let t = &self.timeline;
        let mut q = [0; 40];
        q[..21].copy_from_slice(&[
            self.run,
            self.thread.is_some() as u64,
            self.enabled_at,
            self.last_display,
            self.last_taken.is_some() as u64,
            self.last_taken.unwrap_or(0),
            self.rate.map_or(0, |h| h.get() as u64),
            self.phase,
            self.untaken as u64,
            p.is_some() as u64,
            p.map_or(0, |x| x.at),
            p.map_or(0, |x| x.target),
            p.map_or(0, |x| x.period),
            0,
            self.terminal as u64,
            t.greatest.is_some() as u64,
            t.greatest.unwrap_or(0),
            t.previous.is_some() as u64,
            t.previous.unwrap_or(0),
            t.period,
            self.display_unparks as u64,
        ]);
        q[27] = cfg!(test) as u64;
        q
    }
    fn apply(&mut self, q: &[u64]) {
        self.run = q[0];
        if q[1] == 0 {
            self.thread = None
        }
        self.enabled_at = q[2];
        self.last_display = q[3];
        self.last_taken = (q[4] != 0).then_some(q[5]);
        self.rate = NonZeroU32::new(q[6] as u32);
        self.phase = q[7];
        self.untaken = q[8] as u8;
        self.pending = (q[9] != 0).then_some(DisplayUpdate {
            at: q[10],
            target: q[11],
            period: q[12],
        });
        self.terminal = q[14] != 0;
        self.timeline.greatest = (q[15] != 0).then_some(q[16]);
        self.timeline.previous = (q[17] != 0).then_some(q[18]);
        self.timeline.period = q[19];
        self.display_unparks = q[20] as usize;
    }
    fn send(&mut self, args: [u64; 6]) -> bool {
        let mut q = self.loan();
        q[21..27].copy_from_slice(&args);
        let result = self.rows.exchange(&mut q, &[], &mut []);
        assert!(result <= 1);
        self.apply(&q);
        result == 1
    }
    fn requested(&self) -> Option<UpdateRequest> {
        let mut q = self.loan();
        (self.rows.exchange(&mut q, &[], &mut []) == 1).then_some(UpdateRequest(q[27]))
    }
    fn retire(&mut self) {
        self.send([7, 0, 0, 0, 0, 0]);
    }
    fn reason(&self, count: u64) -> String {
        let mut bytes = vec![0; count as usize];
        let mut q = [0; 40];
        q[21] = 16;
        assert_eq!(self.rows.exchange(&mut q, &[], &mut bytes), 1);
        String::from_utf8(bytes).unwrap()
    }
    fn fault(&mut self) -> Option<String> {
        let mut q = self.loan();
        q[21] = 8;
        let code = self.rows.exchange(&mut q, &[], &mut []);
        assert!(code <= 1);
        self.apply(&q);
        (code == 1).then(|| self.reason(q[27]))
    }
}
impl UpdateSink {
    pub fn requested(&self) -> Option<UpdateRequest> {
        self.0.lock().unwrap().requested()
    }
    pub(super) fn post_callback(&self, pending: &mut Option<UpdateRequest>, post: impl FnOnce()) {
        let state = self.0.lock().unwrap();
        let mut q = state.loan();
        q[21] = 1;
        q[26] = pending.is_some() as u64;
        if state.rows.exchange(&mut q, &[], &mut []) == 1 {
            drop(state);
            *pending = Some(UpdateRequest(q[27]));
            post();
        }
    }
    fn submit(&self, args: [u64; 6]) {
        let mut state = self.0.lock().unwrap();
        if state.send(args) {
            state.thread.as_ref().unwrap().unpark()
        }
    }
    pub fn publish(&self, request: UpdateRequest, u: DisplayUpdate) {
        self.submit([2, request.0, u.at, u.target, u.period, 0])
    }
    pub fn observed(&self, request: UpdateRequest, at: u64) {
        self.submit([3, request.0, at, 0, 0, 0])
    }
    pub(super) fn timeline(
        &self,
        request: UpdateRequest,
        at: u64,
        (n, p): (usize, usize),
        deadline: impl Fn(usize) -> i64,
        target: impl Fn(usize) -> i64,
    ) {
        let mut q = [0; 10];
        {
            let s = self.0.lock().unwrap();
            if s.requested() != Some(request) {
                return;
            }
            q[..4].copy_from_slice(&[at, n as u64, p as u64, s.timeline.previous.is_some() as u64]);
        }
        loop {
            q[6] = match clock_bridge::gv_clock_timeline(&mut q).unwrap() {
                0 => break,
                1 => deadline(q[5] as usize) as u64,
                2 => target(q[5] as usize) as u64,
                _ => panic!("bad timeline cursor"),
            };
        }
        self.submit([4, request.0, at, q[8], q[9], q[7]]);
    }
    pub fn fail(&self, reason: String) {
        self.report_fault(reason, 5)
    }
    pub fn exited(&self, reason: String) {
        self.report_fault(reason, 6)
    }
    fn report_fault(&self, reason: String, op: u64) {
        let mut s = self.0.lock().unwrap();
        let mut q = s.loan();
        q[21] = op;
        let wake = s.rows.exchange(&mut q, reason.as_bytes(), &mut []);
        assert!(wake <= 1);
        s.apply(&q);
        if wake == 1 {
            s.thread.as_ref().unwrap().unpark()
        }
    }
}
impl State {
    // Direct fault injection by the original seeded wake test only.
    fn unpark_display(&mut self) {
        self.display_unparks += 1;
        self.thread.as_ref().unwrap().unpark();
    }
}
