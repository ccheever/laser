use crate::ah_trace::{emit, words};
struct Observed {
    op: u32,
    id: [u64; 4],
    x: Vec<u64>,
    y: Vec<u64>,
}
impl Observed {
    fn new(s: &Session, op: u32, id: [u64; 4]) -> Self {
        let mut x = s.loan()[..12].to_vec();
        x.extend(s.facts(id, 0, false));
        Self {
            op,
            id,
            x,
            y: Vec::new(),
        }
    }
    fn event(&mut self, s: &Session, action: u64, status: u64, detail: bool) {
        self.y.push(action);
        self.x.extend(s.facts(self.id, status, detail));
    }
    fn end(mut self, s: &Session, result: bool) -> bool {
        self.y.push(result as u64);
        self.y.extend(&s.loan()[..12]);
        emit(self.op, &words(&self.x), &words(&self.y));
        result
    }
}
impl Session {
    pub fn take_delta(&mut self) -> Option<&[u8]> {
        let mut log = Observed::new(self, 1, [0; 4]);
        let ok = self.original_take_delta(&mut log).is_some();
        log.end(self, ok).then_some(&self.delta_buf[..])
    }
    pub fn acknowledge_delta(&mut self, seq: u64, r: u64, g: u32) -> bool {
        let mut log = Observed::new(self, 2, [seq, r, g as u64, 0]);
        let ok = self.original_acknowledge_delta(seq, r, g, &mut log);
        log.end(self, ok)
    }
    pub fn refuse_delta(&mut self, seq: u64, r: u64, g: u32) -> bool {
        let mut log = Observed::new(self, 3, [seq, r, g as u64, 0]);
        let ok = self.original_refuse_delta(seq, r, g, &mut log);
        log.end(self, ok)
    }
    pub fn has_pending_revision(&self) -> bool {
        Observed::new(self, 4, [0; 4]).end(self, self.original_has_pending_revision())
    }
    pub fn set_seed_eager_ack_for_test(&mut self, b: bool) {
        let log = Observed::new(self, 6, [b as u64, 0, 0, 0]);
        self.original_set_seed_eager_ack_for_test(b);
        log.end(self, true);
    }
    pub fn set_seed_skip_encoder_reset_on_refuse_for_test(&mut self, b: bool) {
        let log = Observed::new(self, 7, [b as u64, 0, 0, 0]);
        self.original_set_seed_skip_encoder_reset_on_refuse_for_test(b);
        log.end(self, true);
    }
}
impl FlightState {
    pub fn is_in_flight(self) -> bool {
        let v = self.original_is_in_flight();
        emit(9, &words(&self.loan()[..7]), &words(&[v as u64]));
        v
    }
    pub fn seq(self) -> u64 {
        let v = self.original_seq();
        emit(10, &words(&self.loan()[..7]), &words(&[v]));
        v
    }
}
