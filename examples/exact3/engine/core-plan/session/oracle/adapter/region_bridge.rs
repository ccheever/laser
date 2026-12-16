// The program, instances and row payloads are provider loans. The session
// selects their handles and accepts each replacement before we swap loans.
impl MountedRegion {
    fn register(
        port: &port::Port,
        kept: bool,
        forest: bool,
        positions: bool,
        position: RegionPosition,
    ) -> Result<port::Port, CoreFault> {
        let mut msg = [0; 10];
        msg[..3].copy_from_slice(&[kept as u64, forest as u64, positions as u64]);
        msg[3] = u64::from(position.parent.slot) | (u64::from(position.parent.generation) << 32);
        msg[4] = position.cut as u64;
        #[cfg(test)]
        if std::env::var("CP_REGION_FAULT").as_deref() == Ok("skip") {
            return Err(CoreFault::InvalidPlan);
        }
        let status = port.call(138, &mut msg);
        #[cfg(test)]
        let status = if std::env::var("CP_REGION_FAULT").as_deref() == Ok("reply") {
            8
        } else {
            status
        };
        if status != 0 {
            return Err(CoreFault::InvalidPlan);
        }
        Ok(port.clone())
    }

    fn member(&self, member: u64, selection: u32) -> u64 {
        let mut msg = [0; 10];
        msg[0] = member;
        msg[1] = selection.into();
        assert_eq!(self.port.call(139, &mut msg), 0);
        msg[0]
    }

    fn windows(&self) -> Option<&Windows> {
        if self.member(1, crate::WINDOWS) == 0 {
            return None;
        }
        Some(&self.program.downcast_ref::<list::forest::Payload>().unwrap().windows)
    }

    fn program<const SELECT: u32>(&self) -> &dyn core::any::Any {
        match self.member(0, SELECT) {
            1 => self.program.as_ref(),
            2 => self.program.downcast_ref::<list::forest::Payload>().unwrap().program.as_ref(),
            _ => panic!("missing program"),
        }
    }

    fn kept(&self) -> Option<(&crate::KeptLinks, &Box<dyn core::any::Any>)> {
        match self.member(2, 0) {
            0 => None,
            1 => self.rows.as_ref().map(|(link, loan)| (link, loan)),
            _ => panic!("missing row provider"),
        }
    }

    fn install_region(&mut self, change: RegionChange) {
        let mut msg = [0; 10];
        match change {
            RegionChange::Whole { reads, live, rows } => {
                msg[1] = rows.is_some() as u64;
                assert_eq!(self.port.call(140, &mut msg), 0);
                self.rows = rows;
                self.reads = reads;
                self.live = live;
            }
            RegionChange::Rows(patch) => {
                msg[0] = 1;
                assert_eq!(self.port.call(140, &mut msg), 0);
                assert_eq!(self.member(2, 0), 1);
                let (kept, rows) = self.rows.as_mut().expect("kept region");
                (kept.fns.install)(rows.as_mut(), patch, &mut self.live);
            }
            RegionChange::WithWindows(_) => unreachable!("outer region change"),
        }
    }

    fn instances<'a>(&'a self, nested: Option<&'a Instances<Value>>) -> &'a Instances<Value> {
        let mut msg = [0; 10];
        msg[0] = nested.is_some() as u64;
        assert_eq!(self.port.call(141, &mut msg), 0);
        match msg[0] {
            1 => &self.live,
            2 => nested.unwrap(),
            _ => panic!("missing instances"),
        }
    }
}

impl port::Port {
    fn region_position(&self) -> Option<RegionPosition> {
        let mut msg = [0; 10];
        assert_eq!(self.call(217, &mut msg), 0);
        (msg[0] != 0).then(|| RegionPosition {
            parent: SlotId {slot: msg[1] as u32, generation: (msg[1] >> 32) as u32},
            cut: usize::try_from(msg[2]).unwrap(),
        })
    }
}
impl MountedRegion {
    fn position(&self) -> RegionPosition {
        self.port.region_position().unwrap()
    }
}
