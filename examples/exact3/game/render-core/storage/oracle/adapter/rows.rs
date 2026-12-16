// The Rust observer ABI requires a borrowed &[Entry]. Keep its projection
// in the physical chunk, separate from the K directory and row loans.
#[derive(Default)]
struct RowLoans {
    directory: Vec<u32>,
    live: u32,
    rows: Vec<Vec<k::RcOrderEntry>>,
    payloads: Vec<Option<Owner>>,
    available: Vec<u32>,
}

impl RowLoans {
    fn retain(&mut self, used: u32, entry: &Entry) -> k::RcOrderEntry {
        if self.available.len() == used as usize {
            self.available.push(u32::MAX);
            self.payloads.push(None);
        }
        let owner = k::rc_order_payload(&mut self.available, used, 0, true).unwrap();
        assert_ne!(owner, u32::MAX);
        self.payloads[owner as usize] = Some(entry.0 .1.clone());
        k::RcOrderEntry {
            sort: entry.0 .0,
            owner,
            part: u32::from(entry.0 .2),
            slot: entry.1,
        }
    }
    fn directory(&mut self, at: usize, add: bool) -> usize {
        if add && self.directory.len() == self.live as usize {
            self.directory.push(u32::MAX);
            self.rows.push(vec![Default::default(); CHUNK as usize]);
        }
        let result = k::rc_order_directory(&mut self.directory, self.live, at as u32, add).unwrap();
        assert_ne!(result, u64::MAX);
        self.live = (result >> 32) as u32;
        result as u32 as usize
    }
    fn project(&self, chunk: &mut Chunk, index: usize, from: usize, size: usize) {
        chunk.entries.truncate(from);
        chunk
            .entries
            .extend(self.rows[index][from..size].iter().map(|r| {
                let owner = self.payloads[r.owner as usize].as_ref().unwrap().clone();
                Entry((r.sort, owner, r.part as u16), r.slot)
            }));
    }
}
impl List {
    fn count(&self) -> usize {
        // span_bounds constructs read-only fixtures directly in test builds.
        #[cfg(test)]
        if self.loans.directory.is_empty() {
            return self.chunks.len();
        }
        self.loans.live as usize
    }
    fn chunk(&self, i: usize) -> &Chunk {
        #[cfg(test)]
        if self.loans.directory.is_empty() {
            return &self.chunks[i];
        }
        &self.chunks[self.loans.directory[i] as usize]
    }
    #[cfg(test)]
    fn import_fixture(&mut self) {
        if !self.loans.directory.is_empty() {
            return;
        }
        let mut used = 0;
        for (i, c) in self.chunks.iter().enumerate() {
            let physical = self.loans.directory(i, true);
            for (j, e) in c.entries.iter().enumerate() {
                let row = self.loans.retain(used, e);
                self.loans.rows[physical][j] = row;
                used += 1;
            }
        }
        assert_eq!(used, self.len);
    }
    fn install(&mut self, at: usize, id: u32) {
        let i = self.loans.directory(at, true);
        if i == self.chunks.len() {
            self.chunks.push(Chunk {
                id,
                entries: Vec::new(),
            });
        }
        self.chunks[i].id = id;
        self.chunks[i].entries.clear();
    }
    fn retire(&mut self, at: usize, edits: &mut impl Observer, chunks: &mut Chunks) {
        let i = self.loans.directory(at, false);
        let id = self.chunks[i].id;
        self.chunks[i].entries.clear();
        edits.touch(id, &[]);
        chunks.give(id);
    }
    fn change(&mut self, verb: u32, at: usize, slot: usize, value: &Entry, used: u32) {
        let loans = &mut self.loans;
        let i = loans.directory[at] as usize;
        let n = self.chunks[i].entries.len() as u32;
        let row = if verb == 3 {
            loans.retain(used, value)
        } else {
            k::RcOrderEntry {
                sort: value.0 .0,
                ..Default::default()
            }
        };
        let mut other = Vec::new();
        let second = if matches!(verb, 2 | 9) {
            let j = loans.directory[at + 1] as usize;
            other = std::mem::take(&mut loans.rows[j]);
            Some(j)
        } else {
            None
        };
        let m = second.map_or(0, |j| self.chunks[j].entries.len() as u32);
        let removed = (verb == 7).then(|| loans.rows[i][slot].owner);
        let result = k::rc_order_rows(
            &mut loans.rows[i],
            &mut other,
            n,
            m,
            verb,
            slot as u32,
            &row,
        )
        .unwrap();
        assert_ne!(result, u64::MAX);
        if let Some(j) = second {
            loans.rows[j] = other;
            loans.project(&mut self.chunks[j], j, 0, result as u32 as usize);
        }
        let from = if verb == 9 { n as usize } else { slot };
        loans.project(&mut self.chunks[i], i, from, (result >> 32) as usize);
        if let Some(id) = removed {
            let drop = k::rc_order_payload(&mut loans.available, used, id, false).unwrap();
            loans.payloads[drop as usize] = None;
        }
    }
}
