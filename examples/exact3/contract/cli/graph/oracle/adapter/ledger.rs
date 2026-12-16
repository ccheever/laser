// K owns the key buffer, row order, lookup and slot publication.
// This bridge provides initialized capacity and retains the syntax
// owner's Arc and display path for each issued lease ID.
#[derive(Default)]
struct GraphDataLeases {
    index: cli_k::ledger::CliGraphIndex,
    bytes: Vec<u8>,
    rows: Vec<cli_k::ledger::CliGraphEntry>,
    payloads: Vec<LoadedDataFile>,
}

impl GraphDataLeases {
    fn slot(&mut self, key: &Path, insert: bool) -> Option<usize> {
        let path = key.as_os_str().as_encoded_bytes();
        if insert {
            self.bytes.resize(self.index.used as usize + path.len(), 0);
            self.rows
                .resize(self.index.count as usize + 1, Default::default());
        }
        let slot = cli_k::ledger::cli_graph_cache_slot(
            path,
            insert,
            &mut self.index,
            &mut self.bytes,
            &mut self.rows,
        )
        .unwrap();
        usize::try_from(slot).unwrap().checked_sub(1)
    }
}
