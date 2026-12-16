type HoleKey = (u32, u32, u32, u32);

#[derive(Default)]
pub(crate) struct TypedHoles {
    sources: Vec<u32>,
    lines: Vec<u32>,
    columns: Vec<u32>,
    ends: Vec<u32>,
    order: Vec<u32>,
    rows: Vec<(HoleKey, contract_types::HoleInfo)>,
}

impl TypedHoles {
    pub(crate) fn iter(&self) -> impl Iterator<Item = (&HoleKey, &contract_types::HoleInfo)> {
        self.order.iter().map(|&i| {
            let (key, value) = &self.rows[i as usize];
            (key, value)
        })
    }

    pub(crate) fn get(&self, key: &HoleKey) -> Option<&contract_types::HoleInfo> {
        let i = cli_k::holes::cli_hole_find(
            &self.sources, &self.lines, &self.columns, &self.ends, &self.order,
            key.0, key.1, key.2, key.3,
        ).unwrap();
        if i == -1 { None } else { Some(&self.rows[usize::try_from(i).unwrap()].1) }
    }

    fn publish(&mut self, input: impl Iterator<Item = (HoleKey, contract_types::HoleInfo)>) {
        for (key, value) in input {
            self.sources.push(key.0);
            self.lines.push(key.1);
            self.columns.push(key.2);
            self.ends.push(key.3);
            self.rows.push((key, value));
        }
        self.order.resize(self.rows.len(), 0);
        let count = cli_k::holes::cli_hole_index(
            &self.sources, &self.lines, &self.columns, &self.ends, &mut self.order,
        ).unwrap();
        self.order.truncate(usize::try_from(count).unwrap());
    }
}
