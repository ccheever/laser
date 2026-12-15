use crate::k;
fn words(f: &Fact) -> [u64; 6] {
    [
        f.handle,
        f.asked.into(),
        f.frames.into(),
        f.width.into(),
        f.height.into(),
        f.ticks.into(),
    ]
}
fn values(rows: &[Fact]) -> Vec<u64> {
    rows.iter().flat_map(words).collect()
}
impl Facts {
    pub fn new(rows: Vec<Fact>) -> Self {
        let keys = rows.iter().map(|f| f.handle).collect::<Vec<_>>();
        let mut order = vec![0; keys.len()];
        assert!(k::ga_facts_sort(&keys, &mut order).unwrap());
        Self {
            rows: order.into_iter().map(|i| rows[i as usize]).collect(),
        }
    }
    pub fn rows(&self) -> &[Fact] {
        &self.rows
    }
    fn get(&self, id: u64, bit: u8) -> [u32; 2] {
        let mut answer = [0; 2];
        let mut range = [0, self.rows.len().try_into().unwrap(), 0, 0];
        let mut row = [0; 6];
        loop {
            match k::ga_probe(id, bit.into(), &row, &mut range, &mut answer).unwrap() {
                1 => row = words(&self.rows[range[2] as usize]),
                0 => return answer,
                _ => not_asked(id, bit),
            }
        }
    }
    pub fn frames(&self, p: Picture) -> u32 {
        self.get(p.0, FRAMES)[0]
    }
    pub fn size(&self, p: Picture) -> [u32; 2] {
        self.get(p.0, SIZE)
    }
    pub fn ticks(&self, s: Sound) -> u32 {
        self.get(s.0, TICKS)[0]
    }
}
pub fn resolve(facts: Facts, _: &Registration) -> Result<Facts, Fragment> {
    let mut id = [0];
    match k::ga_resolve(&values(&facts.rows), &mut id).unwrap() {
        0 => Ok(facts),
        800 => Err(order(id[0])),
        801 => Err(unasked(id[0])),
        _ => unreachable!(),
    }
}
