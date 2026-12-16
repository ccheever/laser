use crate::ah_k as k;

impl FlightState {
    pub fn is_in_flight(self) -> bool {
        k::ah_flight_step(&self.loan(), 9, &[0; 13]).unwrap() != 0
    }
    pub fn seq(self) -> u64 {
        k::ah_flight_step(&self.loan(), 10, &[0; 13]).unwrap()
    }
}

impl Session {
    pub fn flight_state(&self) -> FlightState {
        let mut s = [0; 7];
        assert!(k::ah_flight_state(&self.flight, &mut s).unwrap());
        match s[0] {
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
        }
    }
    pub fn in_flight_seq(&self) -> u64 {
        self.flight_state().seq()
    }
    pub fn has_pending_revision(&self) -> bool {
        let mut s = self.flight;
        s[8] = self.pending_theme_refresh as u64;
        k::ah_flight_step(&s, 4, &self.facts([0; 4], 0, false)).unwrap() != 0
    }
    pub fn set_seed_eager_ack_for_test(&mut self, b: bool) {
        self.run_flight(6, [b as u64, 0, 0, 0], &mut Vec::new());
    }
    pub fn set_seed_skip_encoder_reset_on_refuse_for_test(&mut self, b: bool) {
        self.run_flight(7, [b as u64, 0, 0, 0], &mut Vec::new());
    }
    pub fn take_delta(&mut self) -> Option<&[u8]> {
        self.run_flight(1, [0; 4], &mut Vec::new())
            .then(|| &self.delta_buf[..])
    }
    pub fn acknowledge_delta(&mut self, seq: u64, r: u64, g: u32) -> bool {
        self.run_flight(2, [seq, r, g as u64, 0], &mut Vec::new())
    }
    pub fn refuse_delta(&mut self, seq: u64, r: u64, g: u32) -> bool {
        self.run_flight(3, [seq, r, g as u64, 0], &mut Vec::new())
    }
    pub fn acknowledge_in_flight(&mut self) -> bool {
        self.run_flight(5, [0; 4], &mut Vec::new())
    }
    pub fn take_and_acknowledge_delta(&mut self) -> Option<Vec<u8>> {
        let mut buf = Vec::new();
        self.run_flight(8, [0; 4], &mut buf).then_some(buf)
    }
    fn facts(&self, id: [u64; 4], status: u64, detail: bool) -> [u64; 13] {
        let h = self.snapshot.header;
        let n = self.roots.len().try_into().unwrap_or(u32::MAX);
        #[cfg(all(exact_native, exact_dialogs))]
        let d = [
            self.dialogs.pending_tail_sync as u64,
            (!self.dialogs.deferred_invokers.is_empty()) as u64,
            self.dialogs.dialog_commands_enabled as u64,
        ];
        #[cfg(not(all(exact_native, exact_dialogs)))]
        let d = [0; 3];
        [
            id[0],
            id[1],
            id[2],
            id[3],
            k::ah_flight_roots(&[1, 0, n], n).unwrap() as u64,
            d[0],
            d[1],
            d[2],
            status,
            detail as u64,
            h.session,
            h.revision,
            h.generation as u64,
        ]
    }
    fn run_flight(&mut self, mut op: u32, mut id: [u64; 4], buf: &mut Vec<u8>) -> bool {
        let owner = self.snapshot.header;
        self.flight[8] = self.pending_theme_refresh as u64;
        let mut overflow = None;
        let mut status = 0;
        let mut detail = false;
        let mut frame = None;
        let mut renewed = Vec::new();
        #[cfg(all(exact_native, exact_dialogs))]
        let mut commands = Vec::new();
        loop {
            let facts = self.facts(id, status, detail);
            let ticket = self.flight[14];
            op = k::ah_flight_drive(
                &mut self.flight,
                op,
                &facts,
                ticket,
                owner.session,
                owner.generation,
            )
            .unwrap();
            self.pending_theme_refresh = self.flight[8] != 0;
            if let Some(payload) = overflow.take() {
                std::panic::resume_unwind(payload);
            }
            let s = &self.flight;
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
                        #[cfg(any(exact_dynamic_colours, exact_no_scene_colours))]
                        let roles = 0;
                        #[cfg(not(any(exact_dynamic_colours, exact_no_scene_colours)))]
                        let roles = rev.colour_roles.len().try_into().unwrap_or(u32::MAX);
                        #[cfg(all(not(exact_dynamic_colours), exact_canvas_images))]
                        let inks: Vec<u32> = rev.imagery.iter().map(|v| v.symbol_ink).collect();
                        #[cfg(any(exact_dynamic_colours, not(exact_canvas_images)))]
                        let inks: [u32; 0] = [];
                        let mut remaining = inks.as_slice();
                        loop {
                            let (inks, rest) =
                                remaining.split_at(remaining.len().min(u32::MAX as usize));
                            status =
                                k::ah_flight_revision(cfg!(exact_dynamic_colours), roles, inks)
                                    .unwrap();
                            if status != 1 || rest.is_empty() {
                                break;
                            }
                            remaining = rest;
                        }
                        frame = Some(rev);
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
                #[cfg(any(exact_back_fence, not(target_os = "android")))]
                25 => {
                    self.snapshot_back_top = self.engine.back_top_visit();
                    self.publish_visits(&self.engine.back_popped_visits());
                    self.snapshot_col_rects = self.column_rects();
                    #[cfg(not(exact_native))]
                    {
                        self.snapshot_selected_orders = self.engine.selected_tab_orders();
                    }
                    #[cfg(exact_native)]
                    {
                        self.snapshot_back_guarded = self.engine.back_top_is_guarded();
                    }
                }
                #[cfg(any(exact_back_fence, not(target_os = "android")))]
                26 => {
                    self.snapshot_back_top = None;
                    self.publish_visits(&[]);
                    self.snapshot_col_rects.clear();
                    #[cfg(not(exact_native))]
                    {
                        self.snapshot_selected_orders = None;
                    }
                    #[cfg(exact_native)]
                    {
                        self.snapshot_back_guarded = false;
                    }
                }
                #[cfg(all(not(exact_back_fence), target_os = "android"))]
                25 | 26 => {}
                27 => {
                    #[cfg(all(exact_native, exact_hrefs))]
                    {
                        self.snapshot_auth_epoch = self.engine.seen_auth_epoch();
                    }
                    renewed = self.engine_mut().take_renewed_views();
                }
                #[cfg(all(exact_native, exact_dialogs))]
                28 => detail = self.dialogs.reconcile(&self.snapshot).1,
                #[cfg(all(exact_native, exact_dialogs))]
                29 => self.sync_presented_dialogs_to_engine(),
                #[cfg(all(exact_native, exact_dialogs))]
                30 | 36 | 40 => self.flush_deferred_invokers(self.dialogs.last_now_ms),
                #[cfg(not(all(exact_native, exact_dialogs)))]
                28 => {}
                31 | 32 => self.encode_delta(frame.as_ref().unwrap(), &renewed, op == 32),
                33 => self.encode_whole_from_snapshot(
                    self.snapshot.header.revision,
                    self.snapshot.header.generation,
                ),
                #[cfg(all(exact_native, exact_dialogs))]
                34 => self.encode_dialog_tail_only(
                    self.snapshot.header.revision,
                    self.snapshot.header.generation,
                ),
                35 => {
                    let _ = self.engine.acknowledge(fresh());
                }
                37 => status = (self.engine.acknowledge(ack()) == Verdict::Accepted) as u64,
                #[cfg(all(exact_native, exact_dialogs))]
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
                #[cfg(all(exact_native, exact_dialogs))]
                39 => {
                    let _ = self.apply_dialog_commands(&commands);
                }
                42 => status = (self.engine.refuse(ack()) == Verdict::Accepted) as u64,
                43 => {
                    buf.resize(self.delta_buf.len(), 0);
                    for (src, dst) in self
                        .delta_buf
                        .chunks(u32::MAX as usize)
                        .zip(buf.chunks_mut(u32::MAX as usize))
                    {
                        let n = k::ah_flight_copy(src, dst).unwrap() as usize;
                        assert_eq!(n, src.len());
                    }
                }
                44 => {
                    // Only rustc knows the caller's overflow-checks setting.
                    // K has detected the carry. Report the policy before
                    // propagating a panic, so the next take is possible.
                    overflow = std::panic::catch_unwind(|| {
                        let _ = std::hint::black_box(u64::MAX) + 1;
                    })
                    .err();
                    status = overflow.is_none() as u64;
                }
                _ => unreachable!("unexpected K request {op}"),
            }
        }
    }
}
