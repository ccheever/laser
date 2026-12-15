use core::cell::RefCell;
use gd_place::cells::host::Session;

struct Occupancy {
    session: Option<RefCell<Session>>,
}

impl Default for Occupancy {
    fn default() -> Self {
        let mut session = Session::new(1).unwrap();
        session.create(0).unwrap();
        Self {
            session: Some(RefCell::new(session)),
        }
    }
}

impl Occupancy {
    // Used only by the stock private probe test to set its initial cells.
    #[cfg(test)]
    fn set(&mut self, [x, y]: [i64; 2]) {
        assert!(self
            .session
            .as_mut()
            .unwrap()
            .get_mut()
            .set(0, x as u32, y as u32)
            .unwrap());
    }
}
#[cfg(test)]
#[derive(Clone, Copy)]
struct Candidate {
    start: [i64; 2],
    cell: [i64; 2],
}
#[cfg(test)]
impl Candidate {
    fn new(start: [i64; 2]) -> Self {
        Self { start, cell: start }
    }
}
#[cfg(test)]
enum Phase {
    Probe(Candidate),
    Mark,
}
#[cfg(test)]
impl Placement {
    fn probe(&self, candidate: Candidate, item: Item) -> Result<Phase, LayoutRefusal> {
        let mut dst = [0; 4];
        let src = [
            self.first[0] as u64,
            self.first[1] as u64,
            self.end[0] as u64,
            self.end[1] as u64,
            item.span[0] as u64,
            item.span[1] as u64,
            self.max_tracks as u64,
            self.minor as u64,
            u64::from(self.group == 2),
            u64::from(item.definite[self.minor].is_some()),
            candidate.start[0] as u64,
            candidate.start[1] as u64,
            candidate.cell[0] as u64,
            candidate.cell[1] as u64,
        ];
        let code = self
            .occupied
            .session
            .as_ref()
            .unwrap()
            .borrow_mut()
            .scan(0, false, &src, &mut dst)
            .unwrap();
        let next = Candidate {
            start: [dst[0] as i64, dst[1] as i64],
            cell: [dst[2] as i64, dst[3] as i64],
        };
        match code {
            0 => Ok(Phase::Probe(next)),
            1 => Ok(Phase::Mark),
            2 => Err(track_limit_for(self.max_tracks)),
            _ => unreachable!(),
        }
    }
}
