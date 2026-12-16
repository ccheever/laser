    fn located_selection(&self, id: &str) -> Option<(usize, usize, usize)> {
        let mut pair = [0; 2];
        if !resident_k::sa_parse(id.as_bytes(), &mut pair).unwrap() { return None; }
        let count = pair[0];
        let extra = self.boards(self.between.len()) + self.selection.len() as u64;
        let points = self.digests.iter().map(|&(turns,digest)| resident_k::SesCheckpoint {turns,digest}).collect::<Vec<_>>();
        let (calls, data) = self.resident_calls(self.between.len());
        let mut prev = resident_k::SesResidentPlace::default();
        loop {
            let p = resident_k::ses_resident_locate(&points, &calls, &data, count, extra,
                prev.found != 0, prev.n, prev.cursor).unwrap();
            if p.found == 0 { return None; }
            let (n, cursor, selected) = (p.n as usize, p.cursor as usize, p.selected as usize);
            if self.selection.includes((n,cursor), selected) &&
                self.selection.checkpoint(self.checkpoint_parts(n,cursor), selected) == id {
                return Some((n,cursor,selected));
            }
            prev = p;
        }
    }
