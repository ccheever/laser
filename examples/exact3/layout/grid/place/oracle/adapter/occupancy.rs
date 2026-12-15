use gd_place::cells::host::Session;
use core::cell::RefCell;

struct Occupancy {
    origin: [i64; 2],
    session: RefCell<Session>,
}

impl Default for Occupancy {
    fn default() -> Self {
        let mut session = Session::new(1).unwrap();
        session.create(0).unwrap();
        Self { origin: [0, 0], session: RefCell::new(session) }
    }
}

impl Occupancy {
    // Used only by the stock private probe test to set its initial cells.
    #[cfg(test)]
    fn set(&mut self, [x, y]: [i64; 2]) {
        assert!(self.session.get_mut().set(0, (x-self.origin[0]) as u32, (y-self.origin[1]) as u32).unwrap());
    }

    fn clear_step(&mut self) -> bool {
        self.session.get_mut().clear_step(0).unwrap()
    }

    fn retire(&mut self, _: &FragmentArena) {
        // Both K arenas are owned by this session, with no host map to enqueue.
        self.session.get_mut().destroy(0).unwrap();
    }
}

impl Placement {
    fn scan_cells(&self, candidate: Candidate, item: Item, mark: bool) -> Result<Phase, LayoutRefusal> {
        let mut dst = [0; 4];
        let src = [
            self.first[0] as u64, self.first[1] as u64,
            self.end[0] as u64, self.end[1] as u64,
            item.span[0] as u64, item.span[1] as u64,
            self.max_tracks as u64, self.minor as u64,
            u64::from(self.group == 2), u64::from(item.definite[self.minor].is_some()),
            candidate.start[0] as u64, candidate.start[1] as u64,
            candidate.cell[0] as u64, candidate.cell[1] as u64,
        ];
        let code = self.occupied.session.borrow_mut().scan(0, mark, &src, &mut dst).unwrap();
        let next = Candidate {
            start: [dst[0] as i64, dst[1] as i64],
            cell: [dst[2] as i64, dst[3] as i64],
        };
        match (code, mark) {
            (0, false) => Ok(Phase::Probe(next)),
            (0, true) | (1, false) => Ok(Phase::Mark(next)),
            (1, true) => Ok(Phase::Placed),
            (2, _) => Err(track_limit_for(self.max_tracks)),
            _ => panic!("unpublished placement cell allocation failed"),
        }
    }

    fn probe(&self, candidate: Candidate, item: Item) -> Result<Phase, LayoutRefusal> {
        self.scan_cells(candidate, item, false)
    }
}
