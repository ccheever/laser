use crate::ah_k::ah_flight_step as step;
impl FlightState {
    pub fn is_in_flight(self) -> bool {
        step(&mut self.loan(), 9, &[0; 13]).unwrap() != 0
    }
    pub fn seq(self) -> u64 {
        step(&mut self.loan(), 10, &[0; 13]).unwrap()
    }
}
impl Session {
    fn publish_loan(&mut self, s: &[u64; 13]) {
        self.flight = match s[0] {
            0 => FlightState::Idle,
            1 => FlightState::InFlight {
                flight_seq: s[1],
                session: s[2],
                revision: s[3],
                generation: s[4] as u32,
                whole: s[5] != 0,
                theme_only: s[6] != 0,
            },
            _ => unreachable!(),
        };
        self.next_flight_seq = s[7];
        self.pending_theme_refresh = s[8] != 0;
        self.need_whole_delta = s[9] != 0;
        self.seed_eager_ack = s[10] != 0;
        self.seed_skip_encoder_reset_on_refuse = s[11] != 0;
    }
    pub fn flight_state(&self) -> FlightState {
        self.flight
    }
    pub fn in_flight_seq(&self) -> u64 {
        self.flight.seq()
    }
    pub fn has_pending_revision(&self) -> bool {
        step(&mut self.loan(), 4, &self.facts([0; 4], 0, false)).unwrap() != 0
    }
    pub fn set_seed_eager_ack_for_test(&mut self, b: bool) {
        self.run_flight(6, [b as u64, 0, 0, 0]);
    }
    pub fn set_seed_skip_encoder_reset_on_refuse_for_test(&mut self, b: bool) {
        self.run_flight(7, [b as u64, 0, 0, 0]);
    }
    pub fn take_delta(&mut self) -> Option<&[u8]> {
        let ok = self.run_flight(1, [0; 4]);
        ok.then_some(&self.delta_buf[..])
    }
    pub fn acknowledge_delta(&mut self, seq: u64, r: u64, g: u32) -> bool {
        self.run_flight(2, [seq, r, g as u64, 0])
    }
    pub fn refuse_delta(&mut self, seq: u64, r: u64, g: u32) -> bool {
        self.run_flight(3, [seq, r, g as u64, 0])
    }
    pub fn acknowledge_in_flight(&mut self) -> bool {
        let mut s = self.loan();
        step(&mut s, 5, &[0; 13]).unwrap() != 0 && self.acknowledge_delta(s[1], s[3], s[4] as u32)
    }
    pub fn take_and_acknowledge_delta(&mut self) -> Option<Vec<u8>> {
        let src = self.take_delta()?;
        let mut buf = Vec::new();
        loop {
            let n = crate::ah_k::ah_flight_copy(src, &mut buf).unwrap() as usize;
            if n == buf.len() {
                break;
            }
            buf.resize(n, 0);
        }
        self.acknowledge_in_flight();
        Some(buf)
    }
    fn run_flight(&mut self, mut op: u32, mut id: [u64; 4]) -> bool {
        let mut s = self.loan();
        let mut status = 0;
        let mut detail = false;
        let mut frame = None;
        let mut renewed = Vec::new();
        let mut commands = Vec::new();
        loop {
            op = step(&mut s, op, &self.facts(id, status, detail)).unwrap() as u32;
            self.publish_loan(&s);
            status = 0;
            detail = false;
            let ack = || Acknowledgement::new(s[2], s[3], s[4] as u32);
            let fresh = || Acknowledgement::new(id[0], id[1], id[2] as u32);
            match op {
                0 => return false,
                1 => return true,
                20 => match self.engine.take_revision() {
                    Ok(Some(rev)) => {
                        let h = rev.header;
                        id = [h.session, h.revision, h.generation as u64, h.whole as u64];
                        frame = Some(rev);
                        status = 1;
                    }
                    Ok(None) => {}
                    Err(err) => {
                        self.error = err;
                        status = 2;
                    }
                },
                21 => match self.snapshot.apply(frame.as_ref().unwrap()) {
                    Ok(_) => {
                        status = 1;
                        detail = !self.snapshot.entries().is_empty();
                    }
                    Err(err) => {
                        self.error = err;
                    }
                },
                22 => {
                    self.error =
                        "scene emitted colour roles without --cfg exact_dynamic_colours".into();
                    let _ = self.engine.refuse(fresh());
                }
                23 => {
                    let _ = self.engine.refuse(fresh());
                }
                24 | 41 => self.invalidate_encoder_caches(),
                25 => {
                    self.snapshot_back_top = self.engine.back_top_visit();
                    self.snapshot_back_popped = self.engine.back_popped_visits();
                    self.snapshot_col_rects = self.column_rects();
                    self.snapshot_back_guarded = self.engine.back_top_is_guarded();
                }
                26 => {
                    self.snapshot_back_top = None;
                    self.snapshot_back_popped.clear();
                    self.snapshot_col_rects.clear();
                    self.snapshot_back_guarded = false;
                }
                27 => {
                    self.snapshot_auth_epoch = self.engine.seen_auth_epoch();
                    renewed = self.engine_mut().take_renewed_views();
                }
                28 => detail = self.dialogs.reconcile(&self.snapshot).1,
                29 => self.sync_presented_dialogs_to_engine(),
                30 | 36 | 40 => self.flush_deferred_invokers(self.dialogs.last_now_ms),
                31 | 32 => self.encode_delta(frame.as_ref().unwrap(), &renewed, op == 32),
                33 => self.encode_whole_from_snapshot(
                    self.snapshot.header.revision,
                    self.snapshot.header.generation,
                ),
                34 => self.encode_dialog_tail_only(
                    self.snapshot.header.revision,
                    self.snapshot.header.generation,
                ),
                35 => {
                    let _ = self.engine.acknowledge(fresh());
                }
                37 => status = (self.engine.acknowledge(ack()) == Verdict::Accepted) as u64,
                38 => {
                    if let Ok(cmds) = exact_engine_api::DialogCommands::acknowledge_dialogs(
                        &mut self.engine,
                        ack(),
                    ) {
                        status = 1;
                        commands = cmds;
                        detail = !commands.is_empty();
                    }
                }
                39 => {
                    let _ = self.apply_dialog_commands(&commands);
                }
                42 => status = (self.engine.refuse(ack()) == Verdict::Accepted) as u64,
                _ => unreachable!("unexpected K request {op}"),
            }
        }
    }
}
