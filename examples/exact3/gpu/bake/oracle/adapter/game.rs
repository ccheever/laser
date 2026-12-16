struct Plan<'a> {
    rows: &'a [ShaderRequest<'a>],
    jobs: Vec<u32>,
}

impl<'a> Plan<'a> {
    fn metal(&self) -> impl Iterator<Item = (&'a str, &'a [VertexLayout])> + '_ {
        self.jobs.chunks_exact(2).map(|pair| {
            let r = &self.rows[pair[0] as usize];
            (r.wgsl, r.vertices)
        })
    }
    #[cfg(any(feature = "vulkan", test))]
    fn vulkan(&self) -> impl Iterator<Item = (&'a str, Vec<&'a [VertexLayout]>)> + '_ {
        self.jobs
            .chunks_exact(2)
            .enumerate()
            .filter(|(_, pair)| pair[1] != 0)
            .map(|(i, pair)| {
                let group = &self.jobs[2 * i..2 * (i + pair[1] as usize)];
                let layouts = group
                    .chunks_exact(2)
                    .map(|job| self.rows[job[0] as usize].vertices);
                (self.rows[pair[0] as usize].wgsl, layouts.collect())
            })
    }
}

fn select<'a>(ledger: &'a GameShaderLedger<'a>, game: &str) -> Result<Plan<'a>, String> {
    let mut names = Vec::new();
    let mut ends = Vec::new();
    for key in ledger.keys() {
        names.extend(key.as_bytes());
        ends.push(names.len().try_into().unwrap());
    }
    let id = crate::ffi::gb_lookup(&names, &ends, game.as_bytes()).unwrap();
    let selected = ledger.values().nth(id as usize);
    let rows = selected.map(Vec::as_slice).unwrap_or_default();
    let mut jobs = vec![0; 2 * rows.len()];
    let result = crate::ffi::gb_census(selected.is_some(), &ledger_bytes(rows), &mut jobs).unwrap();
    let code = (result >> 32) as u32;
    if code != 0 {
        let mut text = vec![0; (game.len() + 128).min(u32::MAX as usize)];
        let n = crate::ffi::gb_census_error(code, game.as_bytes(), &mut text).unwrap();
        if n == u32::MAX {
            return Err("invalid ledger or out of storage".into());
        }
        text.truncate(n as usize);
        return Err(String::from_utf8(text).unwrap());
    }
    jobs.truncate(2 * result as usize);
    Ok(Plan { rows, jobs })
}
