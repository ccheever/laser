// The schedule projection has its own resource table. Edges are stored
// separately so an invalid prerequisite remains observable as a blocked row.
use super::schedule::Job;

#[derive(Default)]
struct Packet {
    words: Vec<u64>,
    names: Vec<u64>,
    text: String,
    offsets: Vec<u32>,
    edges: Vec<u32>,
    seconds: Vec<u64>,
    early: Vec<u8>,
}

fn index(i: usize) -> u32 {
    u32::try_from(i).unwrap()
}

fn span(start: usize, count: usize) -> u64 {
    u64::from(index(start)) << 32 | u64::from(index(count))
}

impl Packet {
    fn list(&mut self, values: &[String]) -> u64 {
        let range = span(self.names.len(), values.len());
        for value in values {
            self.names.push(span(self.text.len(), value.len()));
            self.text.push_str(value);
        }
        range
    }

    fn pack(jobs: &[Job], seconds: &[f64], early: &[bool]) -> Self {
        let mut p = Self::default();
        for j in jobs {
            let exclusive = p.list(&j.exclusive);
            let reads = p.list(&j.reads);
            p.words.extend([
                j.seconds.to_bits(), j.quiet as u64, j.publishes as u64,
                j.simulator_slots as u64, j.pools.simulator as u64,
                j.pools.browser as u64, j.pools.early_target as u64,
                exclusive, reads,
            ]);
            p.offsets.push(index(p.edges.len()));
            p.edges.extend(j.after.iter().map(|&i| u32::try_from(i).unwrap_or(u32::MAX)));
        }
        p.offsets.push(index(p.edges.len()));
        p.seconds.extend(seconds.iter().map(|s| s.to_bits()));
        p.early.extend(early.iter().map(|&e| e as u8));
        p
    }
}
