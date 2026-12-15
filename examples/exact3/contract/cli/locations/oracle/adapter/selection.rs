impl SourceMap {
    /// Packed selection keys in lowering order.
    pub fn selection_keys(&self) -> impl Iterator<Item = u64> + '_ {
        let mut rows = vec![];
        for r in &self.sites.selections {
            rows.extend([
                r.key,
                r.candidates.len() as u64,
                r.winner.offset as u64,
                r.guards.len() as u64,
                r.inputs.len() as u64,
            ]);
        }
        let mut dst = vec![0; self.sites.selections.len()];
        let n = cli_k::cli_source_map_selection_keys(&rows, &mut dst).unwrap();
        dst.truncate(n.try_into().unwrap());
        dst.into_iter()
    }

    /// Development table with optional selection records.
    pub fn selection_table(&self, plan: &[u8], app: &std::path::Path) -> Result<Vec<u8>, String> {
        let table = self.development_table(plan, app)?;
        let selections = self.selection_sites(plan)?;
        let data = if selections == Value::Null {
            vec![]
        } else {
            serde_json::to_vec(&selections).map_err(|e| e.to_string())?
        };
        let mut dst = vec![0; table.len() + 4 + data.len()];
        let n = cli_k::cli_source_map_selection_table(&table, &data, &mut dst).unwrap();
        dst.truncate(n.try_into().unwrap());
        Ok(dst)
    }
}
