struct Plan<'a>(Vec<(&'a str, Vec<&'a [VertexLayout]>)>);

impl<'a> Plan<'a> {
    fn metal(&self) -> impl Iterator<Item = (&'a str, &'a [VertexLayout])> + '_ {
        self.0
            .iter()
            .flat_map(|(s, ls)| ls.iter().map(|l| (*s, *l)))
    }
    #[cfg(any(feature = "vulkan", test))]
    fn vulkan(&self) -> impl Iterator<Item = (&'a str, Vec<&'a [VertexLayout]>)> + '_ {
        self.0.iter().cloned()
    }
}

fn select<'a>(ledger: &GameShaderLedger<'a>, game: &str) -> Result<Plan<'a>, String> {
    let selected = ledger.get(game);
    let rows = selected.map(Vec::as_slice).unwrap_or_default();
    let mut jobs = vec![0; 2 * rows.len()];
    let result = crate::ffi::gb_select(selected.is_some(), &ledger_bytes(rows), &mut jobs).unwrap();
    match result >> 32 {
        0 => (),
        1 => {
            return Err(format!(
                "unknown shader census game {game}; fix: register the game before baking"
            ));
        }
        2 => {
            return Err(format!(
                "{game}: stale source digest; fix: refresh the shader census"
            ));
        }
        3 => {
            return Err(format!(
                "{game}: conflicting source for census digest; fix: refresh the shader census"
            ));
        }
        _ => return Err("invalid ledger or out of storage".into()),
    }
    let mut plan = Plan(Vec::new());
    for pair in jobs[..2 * result as usize].chunks_exact(2) {
        let r = &rows[pair[0] as usize];
        if pair[1] != 0 {
            plan.0.push((r.wgsl, Vec::new()));
        }
        plan.0.last_mut().unwrap().1.push(r.vertices);
    }
    Ok(plan)
}
