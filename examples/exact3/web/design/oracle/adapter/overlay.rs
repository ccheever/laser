// One synchronous loan. The incoming map already supplies canonical
// path identity and order, including non-UTF8 host paths.
struct Overlay<'a> {
    names: Vec<&'a Path>,
    input: Vec<&'a str>,
    rows: Vec<u32>,
}
impl<'a> Overlay<'a> {
    fn new(entry: &'a Path, source: &'a str, imports: &'a BTreeMap<PathBuf, String>) -> Self {
        let mut names = vec![entry];
        let mut input = vec![source];
        let mut rows = Vec::new();
        for (name, text) in imports {
            names.push(name.as_path());
            input.push(text.as_str());
            let h = u32::try_from(names.len()).unwrap();
            rows.extend([if name == entry { 1 } else { h }, h]);
        }
        Self { names, input, rows }
    }
    fn key(&self, path: &Path) -> u32 {
        self.names
            .iter()
            .position(|&p| p == path)
            .map_or(u32::MAX, |i| (i + 1).try_into().unwrap())
    }
    fn project(&self, target: Option<&Path>) -> Result<Vec<u32>, String> {
        let mut dst = vec![0; self.rows.len() + 2];
        let n = k::web_design_overlays(
            1,
            1,
            &self.rows,
            target.map_or(0, |p| self.key(p)),
            if target.is_some() { u32::MAX } else { 0 },
            &mut dst,
        )
        .unwrap();
        if n == -4 {
            return Err("The selected source is outside the published app; reopen the page".into());
        }
        assert_eq!(n, dst.len() as i64);
        Ok(dst)
    }
}

fn overlays(
    app: &Path,
    source: &str,
    imported: &BTreeMap<PathBuf, String>,
) -> Vec<(PathBuf, String)> {
    let path = app.join("app.contract");
    let loan = Overlay::new(&path, source, imported);
    loan.project(None)
        .unwrap()
        .chunks_exact(2)
        .map(|r| {
            (
                loan.names[r[0] as usize - 1].to_owned(),
                loan.input[r[1] as usize - 1].to_owned(),
            )
        })
        .collect()
}
