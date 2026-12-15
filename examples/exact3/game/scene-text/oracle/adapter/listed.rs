#[derive(Default)]
struct Listed {
    types: Vec<(String, Rc<str>, u32)>,
    by_short: crate::index::Index,
    by_path: crate::index::Index,
    endings: Vec<st_k::StKey>,
    order: Vec<u32>,
    seen: Vec<u64>,
}

impl Listed {
    fn add(&mut self, short: &str, path: &str, node: u32, read: &mut u64, _: Seeds) {
        let at = self.by_path.data.len().try_into().unwrap();
        self.by_path.data.extend_from_slice(path.as_bytes());
        let past = self.by_path.data.len().try_into().unwrap();
        let key = st_k::StKey { at, past, major: self.types.len() as u64, minor: 0 };
        let mut ends = vec![0; path.len()/2];
        let count = st_k::st_register(&self.by_path.data, &key, &mut self.seen,
            &mut ends, std::slice::from_mut(read)).unwrap();
        if count == -1 {
            self.by_path.data.truncate(at as usize);
            return;
        }
        self.endings.extend(ends[..usize::try_from(count).unwrap()].iter()
            .map(|&at| st_k::StKey { at, ..key }));
        self.by_path.keys.push(key);
        self.by_short.push(short, 0, 0);
        self.types.push((short.into(), path.into(), node));
    }
    fn finish(&mut self) {
        self.seen = Vec::new();
        self.by_short.build();
        self.by_path.build();
        self.order.resize(self.endings.len(), 0);
        assert!(st_k::st_order(&self.by_path.data, &self.endings, &mut self.order).unwrap());
    }
    fn suffix(&self, written: &str) -> Vec<u32> {
        let mut pair = [0; 2];
        assert!(st_k::st_range(&self.by_path.data, &self.endings, &self.order,
            written.as_bytes(), &mut pair).unwrap());
        self.order[pair[0] as usize..pair[1] as usize].iter()
            .map(|&i| self.endings[i as usize].major.try_into().unwrap()).collect()
    }
}
