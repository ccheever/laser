use session_bindings::ffi as k;

// The typed backing remains in Rust. Each checked pair carries the
// generation K gave it. Zero denotes an unequal structural value.
pub(crate) struct RetentionState {
    offered: Option<Kept>,
    kept: Option<Kept>,
    paths: crate::session::Observations,
    pub(crate) stop: StopMode,
    pub(crate) offered_scan: Option<contract_lower::DesignScan>,
    pub(crate) capture: LowerCapture,
    state: k::CliRetentionState,
    generation: u32,
    incoming: u32,
}
impl RetentionState {
    pub(crate) fn new(offered: Option<Kept>, stop: StopMode, previous: u32) -> Self {
        let id = if offered.is_some() { 0 } else { u32::MAX };
        let state = match stop {
            StopMode::RetentionOnly => k::cli_retention_build(id, 0, 0),
            StopMode::BeforeView => k::cli_check_path_reusing(id, 0, 0, 0),
            StopMode::FirstRefusal => k::cli_check_path_reusing(id, 1, 0, 0),
        }
        .unwrap();
        Self {
            generation: previous,
            incoming: offered.as_ref().map_or(0, |k| k.row.types),
            offered,
            kept: None,
            paths: Default::default(),
            stop,
            offered_scan: None,
            capture: LowerCapture::default(),
            state,
        }
    }

    pub(crate) fn reuse(
        &mut self,
        file: &File,
        strings: &Option<Arc<Strings>>,
        mapped: bool,
    ) -> Option<(Types, Expanded)> {
        let old = self.offered.as_ref()?;
        let mut designs = file.design.iter().chain(&file.package_designs);
        let count =
            u32::try_from(file.package_designs.len() + usize::from(file.design.is_some())).unwrap();
        let (mut done, mut ok) = (0, true);
        loop {
            match k::cli_retention_next(&self.state, count, done, ok).unwrap() {
                u32::MAX => break,
                i if i == u32::MAX - 1 => return None,
                i => {
                    assert_eq!(i, done);
                    ok = exact_forma::parse(&designs.next().unwrap().text).is_ok();
                    done += 1;
                }
            }
        }
        let loan = k::cli_take_loan(
            &mut self.state,
            &old.row,
            if old.file == cleared(file) {
                old.row.file
            } else {
                0
            },
            if old.strings == *strings {
                old.row.strings
            } else {
                0
            },
            mapped.into(),
            true,
        )
        .unwrap();
        if loan.types == u32::MAX {
            return None;
        }
        let taken = self
            .offered
            .take()
            .filter(|v| (v.row.types, v.row.expanded) == (loan.types, loan.expanded))
            .expect("checked pair outside the offered loan");
        if loan.scan != u32::MAX {
            assert_eq!(taken.row.scan, loan.scan);
            self.offered_scan = taken.scan;
        }
        Some((taken.types, taken.expanded))
    }
    pub(crate) fn keep(
        &mut self,
        file: &File,
        strings: &Option<Arc<Strings>>,
        mapped: bool,
        checked: contract_types::Checked<'_>,
    ) {
        self.generation = k::cli_next_check(self.generation, self.incoming).unwrap();
        let row = k::cli_save_checked(
            &mut self.state,
            self.generation,
            u32::from(!std::ptr::eq(file, checked.file)),
            strings.is_some(),
            mapped,
            self.capture.design_scan.is_some(),
        )
        .unwrap();
        if row.file != u32::MAX {
            self.kept = Some(Kept {
                file: cleared(file),
                strings: strings.clone(),
                row,
                types: checked.types,
                expanded: checked.expanded,
                scan: (row.scan != u32::MAX).then(|| self.capture.design_scan.take().unwrap()),
            });
        }
    }
    pub(crate) fn verify(
        &mut self,
        fresh: (&Types, &Expanded),
        reused: (&Types, &Expanded),
    ) -> bool {
        let same = k::cli_retention_verify_bytes(
            &mut self.state,
            format!("{:?}", fresh.0).as_bytes(),
            format!("{:?}", reused.0).as_bytes(),
            fresh.1 == reused.1,
        )
        .unwrap();
        if self.state.offered_scan == u32::MAX {
            self.offered_scan = None;
        }
        same
    }
    pub(crate) fn refused_fresh(&mut self) {
        assert!(k::cli_retention_refused_fresh(&mut self.state).unwrap());
    }
    pub(crate) fn keep_paths(&mut self, paths: &[PathBuf]) {
        if k::cli_capture_paths(&mut self.state, &mut self.paths.store).unwrap() {
            for p in paths {
                self.paths.record(p);
            }
        }
    }
}
