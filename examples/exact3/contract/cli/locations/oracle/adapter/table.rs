fn loc_error(code: i64) -> String {
    let mut text = vec![0; 128];
    let n = cli_k::cli_loc_error(code, &mut text).unwrap();
    text.truncate(n.try_into().unwrap());
    String::from_utf8(text).unwrap()
}

struct LocEntries {
    bytes: Box<[u8]>,
    index: Vec<u32>,
    rows: Vec<((u8, u64), DevelopmentLocation)>,
}
impl LocEntries {
    fn rank(&self, key: (u8, u64)) -> Option<usize> {
        let i = cli_k::cli_loc_rank(&self.bytes, &self.index, key.0, key.1).unwrap();
        (i != u32::MAX).then_some(i as usize)
    }
    #[cfg(test)]
    fn keys(&self) -> impl Iterator<Item = &(u8, u64)> {
        self.rows.iter().map(|r| &r.0)
    }
    #[cfg(test)]
    fn values(&self) -> impl Iterator<Item = &DevelopmentLocation> {
        self.rows.iter().map(|r| &r.1)
    }
    // The original corruption test removes a row *after* validation.
    #[cfg(test)]
    fn remove(&mut self, key: &(u8, u64)) -> Option<DevelopmentLocation> {
        let i = self.rank(*key)?;
        self.index.remove(i + 1);
        Some(self.rows.remove(i).1)
    }
}
impl SourceMap {
    /// Validate and index a plan-bound development envelope.
    pub fn read_development_table(bytes: &[u8], plan: &[u8]) -> Result<DevelopmentTable, String> {
        let mut index = vec![0; bytes.len() / 37 + 1];
        let mut buf = vec![0; 10 * (bytes.len() / 37)];
        let mut plan_digest = [0; 32];
        let mut label = vec![0; 73];
        let n = cli_k::cli_loc_table(
            bytes,
            plan,
            &mut index,
            &mut buf,
            &mut plan_digest,
            &mut label,
        )
        .unwrap();
        if n < 0 {
            return Err(loc_error(n));
        }
        index.truncate(n as usize + 1);
        let contract_revision = (index[0] != 0).then(|| String::from_utf8(label).unwrap());
        let rows = buf[..n as usize * 10]
            .chunks_exact(10)
            .map(|r| {
                let key = (r[0] as u8, r[1]);
                let path =
                    String::from_utf8(bytes[r[2] as usize..][..r[3] as usize].to_vec()).unwrap();
                (
                    key,
                    DevelopmentLocation {
                        path,
                        range: [r[4] as u32, r[5] as u32],
                        position: std::array::from_fn(|i| r[i + 6] as u32),
                    },
                )
            })
            .collect();
        Ok(DevelopmentTable {
            plan_digest,
            entries: LocEntries {
                bytes: bytes.into(),
                index,
                rows,
            },
            contract_revision,
        })
    }
}
impl DevelopmentTable {
    /// The validated plan identity.
    pub fn plan_digest(&self) -> [u8; 32] {
        self.plan_digest
    }
    /// The captured contract revision.
    pub fn contract_revision(&self) -> Option<&str> {
        self.contract_revision.as_deref()
    }
    /// Look up a location in the sorted index.
    pub fn get(&self, kind: u8, id: u64) -> Option<&DevelopmentLocation> {
        Some(&self.entries.rows[self.entries.rank((kind, id))?].1)
    }
    /// Compiled use.
    pub fn component_use(&self, id: exact_plan::ComponentUsesId) -> Option<&DevelopmentLocation> {
        self.get(COMPONENT_USE_SITE, id.0.into())
    }
    /// Ordered node locations.
    pub fn node_locations(&self) -> impl Iterator<Item = (u64, &DevelopmentLocation)> {
        let count =
            cli_k::cli_development_table_node_locations(&self.entries.bytes, &self.entries.index)
                .unwrap();
        self.entries.rows[..count as usize]
            .iter()
            .map(|(k, r)| (k.1, r))
    }
    /// Narrowest matching extents in node order.
    pub fn nodes_at(&self, path: &str, line: u32, col: u32) -> Vec<(u64, &DevelopmentLocation)> {
        let mut ids = vec![0; self.entries.rows.len()];
        let n = cli_k::cli_development_table_nodes_at(
            &self.entries.bytes,
            &self.entries.index,
            path.as_bytes(),
            line,
            col,
            &mut ids,
        )
        .unwrap();
        ids[..usize::try_from(n).unwrap()]
            .iter()
            .map(|&id| (id, self.get(0, id).unwrap()))
            .collect()
    }
}
