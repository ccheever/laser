fn include(&mut self, edits: &[Edit]) {
    let mut input = Vec::new();
    fn put(input: &mut Vec<u8>, key: &[u8], value: Option<&[u8]>) {
        input.push(u8::from(value.is_none()));
        for field in std::iter::once(key).chain(value) {
            input.extend((u32::try_from(field.len()).unwrap()).to_le_bytes());
            input.extend(field);
        }
    }
    for (key, value) in self.prefixes.last().unwrap() {
        put(&mut input, key, Some(value));
    }
    for edit in edits {
        match edit {
            Edit::Put(key, v) => put(&mut input, key, Some(v)),
            Edit::Delete(key) => put(&mut input, key, None),
        }
    }
    input.push(2);
    let mut dst = vec![0; input.len() + 4];
    let size = kcuts::sf_include(&input, &mut dst).unwrap();
    let mut b = &dst[..size as usize];
    self.prefixes.push(
        (0..num(&mut b))
            .map(|_| (field(&mut b).to_vec(), field(&mut b).to_vec()))
            .collect(),
    );
}

fn select(&self, rows: &Rows, end: usize, takeover: bool) -> Result<usize, Rule> {
    let same: Vec<u32> = self.prefixes.iter().map(|p| u32::from(p == rows)).collect();
    let flushed: Vec<u32> = self.flushed.iter().map(|&i| u32::try_from(i).unwrap()).collect();
    let mut index = [0];
    match kcuts::sf_prefix(&same, &flushed, u32::try_from(end).unwrap(), takeover, &mut index).unwrap() {
        0 => Ok(index[0] as usize),
        1 => Err(Rule::Strict),
        2 => Err(Rule::WholePrefix),
        _ => Err(Rule::Input),
    }
}
