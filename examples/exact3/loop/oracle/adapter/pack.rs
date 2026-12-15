// Marshal the existing typed projection. Resource equality is decided in K.
#[derive(Default)]
struct Packet {
    words: Vec<u64>,
    names: Vec<u64>,
    text: String,
}

fn index(i: usize) -> u32 {
    u32::try_from(i).expect("Loop projection index exceeds u32")
}

fn ids(indices: &[usize]) -> Vec<u32> {
    indices.iter().copied().map(index).collect()
}

fn span(start: usize, count: usize) -> u64 {
    u64::from(index(start)) << 32 | u64::from(index(count))
}

impl Packet {
    fn name(&mut self, value: &str) -> u64 {
        let view = span(self.text.len(), value.len());
        self.text.push_str(value);
        view
    }

    fn list(&mut self, values: &[String]) -> u64 {
        let view = span(self.names.len(), values.len());
        for value in values {
            let item = self.name(value);
            self.names.push(item);
        }
        view
    }

    fn jobs(jobs: &[Job]) -> Self {
        let mut p = Self::default();
        for j in jobs {
            let writers = p.list(&j.exclusive);
            let readers = p.list(&j.reads);
            p.words.extend([
                j.seconds.to_bits(),
                j.quiet as u64,
                j.publishes as u64,
                j.simulator_slots as u64,
                j.pools.simulator as u64,
                j.pools.browser as u64,
                j.pools.early_target as u64,
                writers,
                readers,
            ]);
        }
        p
    }
}

impl Packet {
    fn publications<'a>(rows: impl Iterator<Item = Option<&'a Unit>>) -> Self {
        let mut p = Self::default();
        for row in rows {
            let publisher = row
                .and_then(|r| r.publishes.as_deref())
                .map(|s| p.name(s))
                .unwrap_or(u64::MAX);
            let reads = p.list(row.map_or(&[][..], |r| r.prebuilt.as_slice()));
            p.words.extend([publisher, reads]);
        }
        p
    }
}
