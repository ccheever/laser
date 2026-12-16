use session_bindings::ffi as k;

// Until the graph join these IDs index call-local equivalent values. The
// zero value denotes the offered object and one denotes a different object.
pub(crate) struct RetentionState {
    offered: Option<Kept>,
    kept: Option<Kept>,
    paths: crate::session::Observations,
    pub(crate) stop: StopMode,
    pub(crate) offered_scan: Option<contract_lower::DesignScan>,
    pub(crate) capture: LowerCapture,
    state: k::CliRetentionState,
}
impl RetentionState {
    pub(crate) fn new(offered: Option<Kept>, stop: StopMode) -> Self {
        let id = if offered.is_some() { 0 } else { u32::MAX };
        let state = match stop {
            StopMode::RetentionOnly => k::cli_retention_build(id, 0, 0),
            StopMode::BeforeView => k::cli_check_path_reusing(id, 0, 0, 0),
            StopMode::FirstRefusal => k::cli_check_path_reusing(id, 1, 0, 0),
        }
        .unwrap();
        Self {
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
        let offer = k::CliKept {
            file: 0,
            strings: 0,
            mapped: old.mapped.into(),
            types: 0,
            expanded: 0,
            scan: if old.scan.is_some() { 0 } else { u32::MAX },
        };
        if !k::cli_retention_reuse(
            &mut self.state,
            &offer,
            u32::from(old.file != cleared(file)),
            u32::from(old.strings != *strings),
            mapped.into(),
            true,
        )
        .unwrap()
        {
            return None;
        }
        let taken = self.offered.take().unwrap();
        if self.state.offered_scan != u32::MAX {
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
        let row = k::CliKept {
            file: 1,
            strings: if strings.is_some() { 1 } else { u32::MAX },
            mapped: mapped.into(),
            types: 1,
            expanded: 1,
            scan: if self.capture.design_scan.is_some() {
                1
            } else {
                u32::MAX
            },
        };
        if k::cli_save_loan(&mut self.state, &row).unwrap() {
            self.kept = Some(Kept {
                file: cleared(file),
                strings: strings.clone(),
                mapped,
                types: checked.types,
                expanded: checked.expanded,
                scan: self.capture.design_scan.take(),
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
