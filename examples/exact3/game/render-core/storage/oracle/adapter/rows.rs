// The Rust observer ABI requires a borrowed &[Entry]. Keep its projection
// in the physical chunk, separate from the K directory and row loans.
#[derive(Default)]
struct RowLoans {
    directory: Vec<u32>,
    live: u32,
    rows: Vec<Vec<k::RcOrderEntry>>,
    sizes: Vec<u32>,
    names: Vec<k::RcStorageKey>,
    bytes: Vec<Option<std::rc::Rc<[u8]>>>,
    available: Vec<u32>,
}

impl RowLoans {
    fn retain(&mut self, used: u32, entry: &Entry) -> k::RcOrderEntry {
        if self.available.len() == used as usize {
            self.available.push(u32::MAX);
            self.names.push(Default::default());
            self.bytes.push(None);
        }
        let owner = k::rc_order_payload(&mut self.available, used, 0, true).unwrap();
        assert_ne!(owner, u32::MAX);
        let (kind, a, b, key) = owner_parts(&entry.0 .1);
        let held = &mut self.bytes[owner as usize];
        *held = (kind == 1).then(|| std::rc::Rc::from(vec![0u8; key.len()]));
        let dst = held
            .as_mut()
            .map(|b| std::rc::Rc::get_mut(b).unwrap())
            .unwrap_or_default();
        assert!(k::rc_storage_keep(&mut self.names, owner, dst, 0, kind, a, b, key).unwrap());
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
            self.sizes.push(0);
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
                let n = self.names[r.owner as usize];
                let owner = match n.tag {
                    1 => Owner::Entity(exact_game_core::Entity {
                        index: n.first,
                        generation: n.second,
                    }),
                    2 => Owner::Instance {
                        scope: (n.first, n.second),
                        key: self.bytes[r.owner as usize].as_ref().unwrap().clone(),
                    },
                    _ => unreachable!(),
                };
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
            self.loans.sizes[physical] = c.entries.len() as u32;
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
        let result = k::rc_storage_edit(
            &mut loans.sizes,
            &mut loans.rows[i],
            &mut other,
            i as u32,
            second.unwrap_or(i) as u32,
            verb,
            slot as u32,
            &row,
        )
        .unwrap();
        assert_ne!(result, u64::MAX);
        if let Some(j) = second {
            loans.rows[j] = other;
            loans.project(&mut self.chunks[j], j, 0, loans.sizes[j] as usize);
        }
        loans.project(
            &mut self.chunks[i],
            i,
            (result >> 32) as usize,
            loans.sizes[i] as usize,
        );
        if result as u32 != u32::MAX {
            let drop =
                k::rc_order_payload(&mut loans.available, used, result as u32, false).unwrap();
            assert!(k::rc_storage_drop(&mut loans.names, drop).unwrap());
            loans.bytes[drop as usize] = None;
        }
    }

    fn width(&self, at: usize) -> u32 {
        if at >= self.count() {
            return 0;
        }
        #[cfg(test)]
        if self.loans.directory.is_empty() {
            return self.chunks[at].entries.len() as u32;
        }
        self.loans.sizes[self.loans.directory[at] as usize]
    }
    fn key(&self, at: usize, slot: usize) -> u64 {
        #[cfg(test)]
        if self.loans.directory.is_empty() {
            return self.chunks[at].entries[slot].0 .0;
        }
        self.loans.rows[self.loans.directory[at] as usize][slot].sort
    }
    fn row_slot(&self, at: usize, slot: usize) -> u32 {
        #[cfg(test)]
        if self.loans.directory.is_empty() {
            return self.chunks[at].entries[slot].1;
        }
        self.loans.rows[self.loans.directory[at] as usize][slot].slot
    }
    fn compare_at(&self, at: usize, slot: usize, entry: &Entry) -> i32 {
        #[cfg(test)]
        if self.loans.directory.is_empty() {
            return compare_entry(&self.chunks[at].entries[slot], entry);
        }
        let r = self.loans.rows[self.loans.directory[at] as usize][slot];
        let name = self.loans.names[r.owner as usize];
        let bytes = self.loans.bytes[r.owner as usize]
            .as_deref()
            .unwrap_or_default();
        let (kind, a, b, key) = owner_parts(&entry.0 .1);
        k::rc_order_cmp(
            r.sort,
            name.tag - 1,
            name.first,
            name.second,
            bytes,
            r.part,
            entry.0 .0,
            kind,
            a,
            b,
            key,
            u32::from(entry.0 .2),
        )
        .unwrap()
    }
    fn publish(&mut self, at: usize, from: usize, order: &mut Mirror) -> u64 {
        let i = self.loans.directory[at] as usize;
        let n = self.loans.sizes[i];
        let start = from as u32;
        if n == start {
            return 0;
        }
        let first = k::rc_order_position(self.chunks[i].id, start).unwrap();
        order.write_run(first, n - start, |dst| {
            assert!(k::rc_storage_publish(&mut self.loans.rows[i], n, start, dst).unwrap());
        })
    }
}
