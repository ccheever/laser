use crate::k;

#[derive(Default)]
struct Map {
    state: [u32; 4],
    nodes: Vec<[u64; 3]>,
}

impl Map {
    fn next(&self, c: &mut [u64; 35]) -> Option<(FileNumber, u64)> {
        k::sw_map_next(&self.state, self.nodes.as_flattened(), c)
            .unwrap()
            .then(|| (c[1] as u32, c[2]))
    }
}

pub(crate) struct Quota<F> {
    pub(crate) state: [u64; 5],
    ask: Rc<dyn Allowance<F>>,
    retired: Map,
}

impl<F: FileLayer> Quota<F> {
    pub(crate) fn open(
        files: &mut F,
        host: &Rc<impl Host<Files = F> + 'static>,
        finished: &[FileNumber],
    ) -> Result<Self, Refusal> {
        let mut quota = Self {
            state: [0; 5],
            ask: Rc::clone(host) as Rc<dyn Allowance<F>>,
            retired: Map::default(),
        };
        quota.read(files, finished)?;
        Ok(quota)
    }

    fn read(&mut self, files: &mut F, finished: &[FileNumber]) -> Result<(), Refusal> {
        let stated = self.ask.read(files);
        self.collect(files, Some((stated, finished)))
    }

    fn collect(
        &mut self,
        files: &mut F,
        ask: Option<(Option<u64>, &[FileNumber])>,
    ) -> Result<(), Refusal> {
        let mut next = [0; 5];
        let allowance = ask.and_then(|(a, _)| a);
        match k::sw_quota_begin(
            &mut self.state,
            &mut next,
            allowance.is_some(),
            allowance.unwrap_or(0),
            ask.is_none(),
        )
        .unwrap()
        {
            0 => return Ok(()),
            1 => (),
            _ => unreachable!(),
        }
        let mut candidate = Map::default();
        let mut c = [0; 35];
        let finished = ask.map_or(&[][..], |(_, f)| f);
        while k::sw_quota_probe(
            finished,
            &self.retired.state,
            self.retired.nodes.as_flattened(),
            ask.is_none(),
            &mut c,
        )
        .unwrap()
        {
            let length = present_length(files, c[1] as u32)?;
            loop {
                let need = k::sw_quota_reply(
                    &mut candidate.state,
                    candidate.nodes.as_flattened_mut(),
                    &c,
                    length.is_some(),
                    length.unwrap_or_default(),
                )
                .unwrap();
                if need == 0 {
                    break;
                }
                assert_ne!(need, u32::MAX);
                candidate.nodes.resize(need as usize, [0; 3]);
            }
        }
        assert!(k::sw_quota_commit(
            &mut self.state,
            &next,
            &candidate.state,
            candidate.nodes.as_flattened()
        )
        .unwrap());
        self.retired = candidate;
        Ok(())
    }

    fn update(&mut self, file: FileNumber, bytes: u64, forget: bool) {
        let map = &mut self.retired;
        loop {
            let need = k::sw_quota_retire(
                &mut self.state,
                &mut map.state,
                map.nodes.as_flattened_mut(),
                file,
                bytes,
                forget,
            )
            .unwrap();
            if need == 0 {
                return;
            }
            assert_ne!(need, u32::MAX);
            map.nodes.resize(need as usize, [0; 3]);
        }
    }

    pub(crate) fn retire(&mut self, file: FileNumber, bytes: u64) {
        self.update(file, bytes, false)
    }
    pub(crate) fn forget_removed(&mut self, file: FileNumber) {
        self.update(file, 0, true)
    }
}

pub(crate) fn put_bytes(key: &[u8], value: Option<&[u8]>) -> u64 {
    k::sw_put_bytes(
        key.len() as u32,
        value.map_or(0, |v| v.len() as u32),
        value.is_none(),
    )
    .unwrap()
}

#[derive(Clone, Copy)]
pub(crate) struct Reservation {
    state: [u64; 4],
    pub(crate) puts: u64,
    pub(crate) max_key: usize,
}

impl Reservation {
    fn new(batch: &Batch, durability: Durability) -> Self {
        let mut r = [0; 4];
        assert!(
            k::sw_reservation(&mut r, true, durability == Durability::Strict, false, 0, 0).unwrap()
        );
        for (key, value) in batch.entries() {
            assert!(k::sw_reservation(
                &mut r,
                false,
                false,
                value.is_none(),
                key.len() as u32,
                value.map_or(0, |v| v.len() as u32)
            )
            .unwrap());
        }
        Self {
            state: r,
            puts: r[1],
            max_key: r[2] as usize,
        }
    }

    pub(crate) fn end(self, start: u64) -> Result<u64, Refusal> {
        let mut end = [0];
        match k::sw_reservation_end(&self.state, start, &mut end).unwrap() {
            0 => Ok(end[0]),
            6 => Err(Refusal::Full),
            _ => unreachable!(),
        }
    }
}

pub(crate) fn run_bound(data: u64, key: usize) -> u64 {
    k::sw_run_bound(data, key as u64).unwrap()
}

impl<F: FileLayer + FileInventory, L> WebStore<F, L> {
    pub(crate) fn holds(&self, more: u64) -> bool {
        let now = self.charge(self.log.end, 0, 0, false)[0];
        k::sw_space_holds(&self.quota.state, now, more, false).unwrap()
    }
    pub(crate) fn awaits_removal(&self, now: u64) -> bool {
        k::sw_space_holds(&self.quota.state, now, 0, true).unwrap()
    }
    pub(crate) fn reservation(&self, batch: &Batch, mode: Durability) -> Option<Reservation> {
        k::sw_space_status(&self.quota.state)
            .unwrap()
            .then(|| Reservation::new(batch, mode))
    }

    pub(crate) fn reserve(
        &mut self,
        reservation: Option<Reservation>,
        asked: &mut bool,
    ) -> Result<(), Refusal> {
        #[cfg(test)]
        if self.defect == Defect::IgnoreAllowance {
            return Ok(());
        }
        let Some(r) = reservation else { return Ok(()) };
        #[cfg(test)]
        if self.defect == Defect::AsksEachCommit {
            self.ask_allowance()?;
        }
        #[cfg(test)]
        if self.defect == Defect::AsksEachReserve {
            *asked = false;
        }
        #[cfg(test)]
        let (force, skip, eager, suppress) = (
            self.defect == Defect::DeleteReservation,
            self.defect == Defect::NoUnit,
            self.defect == Defect::EagerPressure,
            self.defect == Defect::NoPressure,
        );
        #[cfg(not(test))]
        let (force, skip, eager, suppress) = (false, false, false, false);
        let unit = k::sw_space_unit(r.puts, force, skip).unwrap();
        let end = r.end(self.log.end)?;
        let charge = self.charge(end, r.puts, r.max_key, unit);
        #[cfg(test)]
        let charge = if self.defect == Defect::LogOnlyPut {
            [end, 0]
        } else {
            charge
        };
        let fits = self.fits(charge, asked)?;
        let mut pressure = [self.pressed as u32];
        let code = k::sw_space_admit(
            &self.quota.state,
            &r.state,
            self.log.end,
            self.frozen_extent,
            self.runs.len() as u32,
            fits,
            eager,
            suppress,
            &mut pressure,
        )
        .unwrap();
        self.pressed = pressure[0] != 0;
        match code {
            0 => Ok(()),
            5 => Err(Refusal::Busy),
            6 => Err(Refusal::Full),
            _ => unreachable!(),
        }
    }

    pub(crate) fn ask_allowance(&mut self) -> Result<(), Refusal> {
        let finished = &self.requests.finished[..];
        #[cfg(test)]
        let finished = match self.defect {
            Defect::AbsentNeverAsked if self.quota.state[2] == 0 => return Ok(()),
            Defect::LateFigureUncounted => &[],
            _ => finished,
        };
        self.quota.read(self.files.get_mut(), finished)
    }

    pub(crate) fn fits(
        &mut self,
        [now, later]: [u64; 2],
        asked: &mut bool,
    ) -> Result<bool, Refusal> {
        #[cfg(test)]
        let (stale, skip) = (
            self.defect == Defect::StaleAllowance,
            self.defect == Defect::StaleQuota,
        );
        #[cfg(not(test))]
        let (stale, skip) = (false, false);
        let mut state = [*asked as u32, 0];
        loop {
            let op =
                k::sw_space_fits(&self.quota.state, now, later, &mut state, stale, skip).unwrap();
            *asked = state[0] != 0;
            match op {
                1 => self.ask_allowance()?,
                2 => self.quota.collect(self.files.get_mut(), None)?,
                3 => return Ok(true),
                4 => return Ok(false),
                _ => unreachable!(),
            }
        }
    }

    pub(crate) fn charge(&self, end: u64, puts: u64, key: usize, unit: bool) -> [u64; 2] {
        let mut sums = [0, puts, key as u64];
        for job in [&self.rewrite, &self.merge].into_iter().flatten() {
            assert!(k::sw_space_hold(&mut sums, job.reserve, 0, 0).unwrap());
        }
        for run in &self.runs {
            assert!(k::sw_space_hold(
                &mut sums,
                run.file.length,
                run.data_bytes(),
                run.max_key as u64
            )
            .unwrap());
        }
        for rows in [&self.rows, &self.frozen] {
            assert!(k::sw_space_hold(&mut sums, 0, rows.put_bytes, rows.max_key() as u64).unwrap());
        }
        #[cfg(test)]
        let wide = self.defect == Defect::WideReservation;
        #[cfg(not(test))]
        let wide = false;
        let mut need = [0; 2];
        assert!(k::sw_space_need(&sums, end, self.frozen_extent, unit, wide, &mut need).unwrap());
        need
    }

    pub(crate) fn file_space(&self) -> Result<Space, Refusal> {
        let mut files = self.files.try_borrow_mut().map_err(|_| Refusal::Busy)?;
        let mut map = Map::default();
        let mut state = [0; 2];
        let present = files.present();
        let runs: Vec<_> = self.state.runs().map(|r| r.number).collect();
        let retired: Vec<_> = self.retired.iter().flat_map(|&r| r).flatten().collect();
        loop {
            let need = k::sw_space_inventory(
                &mut map.state,
                map.nodes.as_flattened_mut(),
                &mut state,
                self.live(),
                self.state.frozen.unwrap_or(0),
                self.state.frozen.is_some(),
                &present,
                &runs,
                &self.requests.needed,
                &retired,
                &self.requests.finished,
            )
            .unwrap();
            if need == 0 {
                break;
            }
            assert_ne!(need, u32::MAX);
            map.nodes.resize(need as usize, [0; 3]);
        }
        let mut c = [0; 35];
        let mut totals = [0; 2];
        while let Some((file, flag)) = map.next(&mut c) {
            #[cfg(test)]
            if self.defect == Defect::StaleSpace {
                files.len(file).map_err(file_error)?;
            }
            let n = present_length(&mut *files, file)?;
            match k::sw_space_total(&mut totals, flag != 0, n.is_some(), n.unwrap_or(0)).unwrap() {
                0 => (),
                6 => return Err(Refusal::Full),
                _ => unreachable!(),
            }
        }
        Ok(Space {
            disk: totals[0],
            reclaimable: totals[1],
            allowance: k::sw_space_status(&self.quota.state)
                .unwrap()
                .then_some(self.quota.state[1]),
            ..Space::default()
        })
    }
}

pub(crate) fn opening_files(
    files: &impl FileInventory,
    present: &[u32],
    state: crate::manifest::Manifest,
    live: u32,
) -> Vec<u32> {
    let mut c = [0; 4];
    let mut kept = false;
    let manifest = crate::manifest::loan(state);
    let mut finished = vec![];
    loop {
        match k::sw_open_inventory(
            &mut c,
            present,
            &manifest,
            live,
            cfg!(unix),
            kept,
            &mut finished,
        )
        .unwrap()
        {
            0 => {
                finished.truncate(c[3] as usize);
                return finished;
            }
            1 => kept = files.kept(c[2]),
            2 => {
                let size = k::sw_job_storage(c[3], finished.len() as u32).unwrap();
                assert_ne!(size, u32::MAX);
                finished.resize(size as usize, 0);
            }
            _ => unreachable!(),
        }
    }
}
