struct Bound {
    values: Table,
    rows: Vec<u32>,
    pool: Vec<u8>,
}
impl Bound {
    fn new(values: &Table) -> Arc<Self> {
        let mut rows = vec![0; 6 * values.len()];
        let mut pool = Vec::new();
        let mut state = [0; 3];
        for e in values.iter() {
            loop {
                let status = laser_style::ks_len_store(
                    e.name.as_bytes(),
                    e.value.as_bytes(),
                    e.kind as u32,
                    e.role,
                    e.varies,
                    &mut state,
                    &mut rows,
                    &mut pool,
                )
                .unwrap();
                match status {
                    0 => break,
                    1 if state[2] > pool.len() as u64 => pool.resize(state[2] as usize, 0),
                    _ => unreachable!(),
                }
            }
        }
        assert_eq!(state[0] as usize, values.len());
        Arc::new(Self {
            values: values.clone(),
            rows,
            pool,
        })
    }
    fn seek(&self, mode: u32, query: &str, start: u32, inside: bool) -> u64 {
        let v = laser_style::ks_len_seek(
            &self.rows,
            &self.pool,
            query.as_bytes(),
            mode,
            start,
            inside,
        )
        .unwrap();
        assert_ne!(v, u64::MAX);
        v
    }
}
fn lookup(mode: u32, query: &str) -> Option<(Arc<Bound>, usize)> {
    let table = ENTRIES.with(|e| e.borrow().clone())?;
    let at = table.seek(mode, query, 0, INSIDE.with(|i| i.get())) as u32;
    (at != u32::MAX).then_some((table, at as usize))
}

#[derive(Default)]
struct Log {
    state: [u64; 3],
    ends: Vec<u32>,
    pool: Vec<u8>,
    active: bool,
}

impl Log {
    fn names(self) -> Vec<Box<str>> {
        let mut start = 0;
        self.ends[..self.state[1] as usize]
            .iter()
            .map(|&end| {
                let name = std::str::from_utf8(&self.pool[start..end as usize]).unwrap();
                start = end as usize;
                name.into()
            })
            .collect()
    }
    fn push(&mut self, name: &str) {
        loop {
            match laser_style::ks_len_note(
                name.as_bytes(),
                self.active,
                &mut self.state,
                &mut self.ends,
                &mut self.pool,
            )
            .unwrap()
            {
                0 => return,
                1 => {
                    self.ends.resize(self.state[1] as usize + 1, 0);
                    self.pool.resize(self.state[2] as usize + name.len(), 0);
                }
                _ => unreachable!(),
            }
        }
    }
}
