type SourceLoan<'a> = (PathBuf, (&'a str, File));

struct SourceFiles<'a> {
    rows: Vec<SourceLoan<'a>>,
    keys: Vec<u32>,
    names: Vec<u8>,
}

impl<'a> SourceFiles<'a> {
    fn capture(rows: Vec<SourceLoan<'a>>) -> Self {
        use std::os::unix::ffi::OsStrExt;
        let mut paths = Vec::new();
        let mut data = Vec::new();
        for (path, (text, _)) in &rows {
            let raw = path.as_os_str().as_bytes();
            data.extend([
                u32::try_from(paths.len()).unwrap(),
                u32::try_from(raw.len()).unwrap(),
                u32::try_from(text.len()).unwrap(),
            ]);
            paths.extend(raw);
        }
        let mut order = vec![0; data.len()];
        let count = usize::try_from(k::ses_edit_files(&data, &paths, &mut order).unwrap()).unwrap();
        let mut keys = Vec::with_capacity(2 * count);
        let mut names = Vec::new();
        let mut loans = Vec::with_capacity(count);
        let pairs = &order[rows.len()..rows.len() + 2 * count];
        let mut input: Vec<_> = rows
            .into_iter()
            .map(|(key, value)| (Some(key), Some(value)))
            .collect();
        for pair in pairs.chunks_exact(2) {
            let key = input[pair[0] as usize - 1].0.take().unwrap();
            let value = input[pair[1] as usize - 1].1.take().unwrap();
            let raw = key.as_os_str().as_bytes();
            keys.extend([
                u32::try_from(names.len()).unwrap(),
                u32::try_from(raw.len()).unwrap(),
            ]);
            names.extend(raw);
            loans.push((key, value));
        }
        Self {
            rows: loans,
            keys,
            names,
        }
    }

    fn rank(&self, path: &Path) -> Option<usize> {
        use std::os::unix::ffi::OsStrExt;
        let n = k::ses_edit_rank(&self.keys, &self.names, path.as_os_str().as_bytes()).unwrap();
        usize::try_from(n).unwrap().checked_sub(1)
    }
    fn get(&self, path: &Path) -> Option<&(&'a str, File)> {
        Some(&self.rows[self.rank(path)?].1)
    }
    fn into_file(mut self, path: &Path) -> Option<(&'a str, File)> {
        let rank = self.rank(path)?;
        Some(self.rows.swap_remove(rank).1)
    }
    fn iter(&self) -> impl Iterator<Item = (&PathBuf, &(&'a str, File))> {
        self.rows.iter().map(|(path, file)| (path, file))
    }
    fn values(&self) -> impl Iterator<Item = &(&'a str, File)> {
        self.rows.iter().map(|(_, file)| file)
    }
    fn keys(&self) -> impl Iterator<Item = &PathBuf> {
        self.rows.iter().map(|(path, _)| path)
    }
}
impl<'a, const N: usize> From<[SourceLoan<'a>; N]> for SourceFiles<'a> {
    fn from(rows: [SourceLoan<'a>; N]) -> Self {
        Self::capture(Vec::from(rows))
    }
}
impl<'a, P: AsRef<Path> + ?Sized> std::ops::Index<&P> for SourceFiles<'a> {
    type Output = (&'a str, File);
    fn index(&self, path: &P) -> &Self::Output {
        self.get(path.as_ref()).unwrap()
    }
}
