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

fn loc_links(
    folded: &exact_forma::Folding,
    tuple: usize,
    side: usize,
    name: &str,
    mut range: impl FnMut(u32, u32) -> Result<Value, String>,
) -> Result<Vec<Value>, String> {
    let mut data = vec![];
    let mut defs = vec![];
    let mut at = vec![];
    for checked in &folded.tokens {
        let decl = folded
            .design
            .tokens
            .iter()
            .find(|t| t.name.value == checked.name);
        let (pos, value) = if let Some(t) = decl {
            if let Some(i) = checked.by_tuple.selected[tuple][side] {
                let w = &t.whens[i];
                (Some((w.line, w.col)), w.value.value.as_str())
            } else {
                (Some((t.name.line, t.name.col)), t.value.value.as_str())
            }
        } else {
            (None, "")
        };
        at.push(pos);
        for s in [checked.name.as_str(), value] {
            defs.extend([data.len() as u32, s.len() as u32]);
            data.extend_from_slice(s.as_bytes());
        }
    }
    let mut ids = vec![0; at.len()];
    let n = cli_k::cli_token_links(&data, &defs, name.as_bytes(), &mut ids).unwrap();
    ids[..usize::try_from(n).unwrap()]
        .iter()
        .map(|id| {
            let (l, c) = at[*id as usize].ok_or("selected token has no declaration")?;
            range(l, c)
        })
        .collect()
}

fn loc_arm(
    text: &str,
    source: usize,
    arm: &AttributeArms,
) -> Result<Option<[[u32; 2]; 3]>, String> {
    let mut endpoints = vec![];
    let mut mask = 0;
    for (i, [sign, num]) in arm.leaves.into_iter().enumerate() {
        if sign != num {
            mask |= 1 << i;
        }
        endpoints.extend([
            sign.source_id,
            sign.line,
            sign.end_col,
            num.source_id,
            num.line,
            num.col,
        ]);
    }
    for [first, last] in [arm.leaves[0], arm.leaves[1], arm.condition] {
        endpoints.extend([
            first.source_id,
            first.line,
            first.col,
            last.source_id,
            last.line,
            last.end_col,
        ]);
    }
    let mut r = [0; 6];
    match cli_k::cli_loc_attribute_arm(text.as_bytes(), source as u32, mask, &endpoints, &mut r)
        .unwrap()
    {
        3 => Ok(Some([[r[0], r[1]], [r[2], r[3]], [r[4], r[5]]])),
        0 => Ok(None),
        -5 => Err("invalid signed number range".into()),
        _ => Err("invalid attribute arm range".into()),
    }
}
