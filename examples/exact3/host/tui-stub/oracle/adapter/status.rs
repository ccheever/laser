struct DeliveredStatus {
    words: [u64; 10],
    diagnostics: Vec<DiagnosticLoan>,
}

impl DeliveredStatus {
    fn install(enabled: bool) -> Self {
        let mut this = Self {
            words: [0; 10],
            diagnostics: Vec::new(),
        };
        this.edit(0, u64::from(enabled));
        this
    }

    fn edit(&mut self, op: u32, arg: u64) {
        assert!(ffi::tui_status(&mut self.words, op, arg, &[]).unwrap());
    }

    fn deliver(&mut self, st: &ReloadStatus) {
        let packet = [
            u64::from(st.enabled),
            st.generation,
            u64::from(st.auto_reload),
            st.overlay as u64,
            st.phase as u64,
            u64::from(st.pending_contract),
            u64::from(st.pending_ts),
            u64::from(st.can_rollback),
            st.reloads_in_vm as u64,
            st.last_error.as_ref().map_or(u32::MAX as u64, |_| 0),
        ];
        assert!(ffi::tui_status(&mut self.words, 2, 0, &packet).unwrap());
        self.diagnostics = st
            .last_error
            .iter()
            .flatten()
            .map(DiagnosticLoan::from)
            .collect();
    }

    fn overlay(&self) -> OverlayMode {
        [OverlayMode::Auto, OverlayMode::ErrorsOnly, OverlayMode::Off][self.words[3] as usize]
    }

    fn view(&self) -> ReloadStatus {
        let w = &self.words;
        ReloadStatus {
            enabled: w[0] != 0,
            generation: w[1],
            auto_reload: w[2] != 0,
            overlay: self.overlay(),
            phase: [
                ReloadPhase::Idle,
                ReloadPhase::Compiling,
                ReloadPhase::Staged,
                ReloadPhase::WaitingForMatch,
                ReloadPhase::Applying,
                ReloadPhase::Error,
            ][w[4] as usize],
            pending_contract: w[5] != 0,
            pending_ts: w[6] != 0,
            can_rollback: w[7] != 0,
            reloads_in_vm: w[8] as usize,
            last_error: match w[9] {
                0 => Some(self.diagnostics.iter().map(DiagnosticLoan::view).collect()),
                0xffffffff => None,
                _ => unreachable!(),
            },
        }
    }
}

impl Default for ReloadStatus {
    fn default() -> Self {
        DeliveredStatus::install(false).view()
    }
}
