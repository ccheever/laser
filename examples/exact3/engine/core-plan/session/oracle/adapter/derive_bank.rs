impl Port {
    pub(super) fn start_derives(&self, count: usize) -> Result<(), String> {
        let mut msg = [0; 10];
        msg[0] = count as u64;
        match self.call(166, &mut msg) {
            0 => Ok(()),
            6 => Err("AllocationRefused".into()),
            _ => Err("InvalidPlan".into()),
        }
    }

    pub(super) fn install_derive(&self, id: usize, slot: super::SlotsId, authored: usize,
                                 paginated: bool, alias: Option<super::CellId>) -> Result<(), String> {
        let mut msg = [id as u64, u64::from(slot.0), authored as u64, u64::from(paginated),
                       u64::from(alias.is_some()), alias.map_or(0, |cell| cell.0 as u64), 0, 0, 0, 0];
        match self.call(167, &mut msg) {
            0 => Ok(()),
            _ => Err("InvalidPlan".into()),
        }
    }

    pub(super) fn derived(&self, id: u32) -> Option<super::Derived> {
        let mut msg = [0; 10];
        msg[0] = id.into();
        assert_eq!(self.call(168, &mut msg), 0);
        let cell = super::CellId(msg[2] as usize);
        let alias = match msg[0] {
            0 => None,
            1 => Some(super::Alias::Slot(cell)),
            2 => Some(super::Alias::Projection(cell)),
            3 => return None,
            code => panic!("derive class {code}"),
        };
        Some(super::Derived {slot: super::SlotsId(msg[1] as u32), alias})
    }

    pub(super) fn alias_cells(&self) -> impl Iterator<Item=super::CellId> + '_ {
        let mut msg = [0; 10];
        core::iter::from_fn(move || {
            assert_eq!(self.call(169, &mut msg), 0);
            (msg[1] != 0).then(|| super::CellId(msg[2] as usize))
        })
    }
}
