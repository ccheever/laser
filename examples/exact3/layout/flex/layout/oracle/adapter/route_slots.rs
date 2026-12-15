fn route(op: u32, d: [u32; 4]) -> [u32; 6] {
    let mut q = [0; 6];
    flex_k::fx_layout_route(op, &d, &mut q).unwrap();
    q
}
impl SmallLines {
    fn slot(&self, idx: usize) -> [u32; 6] {
        route(
            64,
            [
                self.first.is_some() as u32,
                self.rest.len() as u32,
                idx as u32,
                0,
            ],
        )
    }
    fn len(&self) -> usize {
        self.slot(0)[0] as usize
    }
    fn is_empty(&self) -> bool {
        self.slot(0)[1] != 0
    }
    fn push(&mut self, line: Line) {
        match self.slot(self.len())[2] {
            1 => self.first = Some(line),
            2 => self.rest.push(line),
            _ => unreachable!(),
        }
    }
    fn last(&self) -> Option<&Line> {
        let q = self.slot(0);
        match q[4] {
            0 => None,
            1 => self.first.as_ref(),
            2 => self.rest.get(q[5] as usize),
            _ => unreachable!(),
        }
    }
    fn last_mut(&mut self) -> Option<&mut Line> {
        let q = self.slot(0);
        match q[4] {
            0 => None,
            1 => self.first.as_mut(),
            2 => self.rest.get_mut(q[5] as usize),
            _ => unreachable!(),
        }
    }
}
impl core::ops::Index<usize> for SmallLines {
    type Output = Line;
    fn index(&self, idx: usize) -> &Line {
        let q = self.slot(idx);
        match q[2] {
            1 => self.first.as_ref().expect("line 0"),
            2 => &self.rest[q[3] as usize],
            _ => unreachable!(),
        }
    }
}
impl core::ops::IndexMut<usize> for SmallLines {
    fn index_mut(&mut self, idx: usize) -> &mut Line {
        let q = self.slot(idx);
        match q[2] {
            1 => self.first.as_mut().expect("line 0"),
            2 => &mut self.rest[q[3] as usize],
            _ => unreachable!(),
        }
    }
}
