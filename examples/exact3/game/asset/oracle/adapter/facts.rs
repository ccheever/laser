use crate::k;
pub(crate) fn words(f: &Fact) -> [u64; 6] {
    [
        f.handle,
        f.asked.into(),
        f.frames.into(),
        f.width.into(),
        f.height.into(),
        f.ticks.into(),
    ]
}
pub(crate) fn values(rows: &[Fact]) -> Vec<u64> {
    rows.iter().flat_map(words).collect()
}
impl Facts {
    pub fn new(rows: Vec<Fact>) -> Self {
        let keys = rows.iter().map(|f| f.handle).collect::<Vec<_>>();
        let mut order = vec![0; keys.len()];
        assert!(k::ga_facts_sort(&keys, &mut order).unwrap());
        let mut sorted = vec![0; rows.len() * 6];
        assert!(k::ga_sorted(&values(&rows), &order, &mut sorted).unwrap());
        from_words(&sorted)
    }
    pub fn rows(&self) -> &[Fact] {
        let count = k::ga_fact_rows(self.rows.len() as u64).unwrap();
        assert_ne!(count, u32::MAX, "fact table exceeds the portable limit");
        &self.rows[..count as usize]
    }
    fn get(&self, id: u64, bit: u8) -> [u32; 2] {
        let mut answer = [0; 2];
        let mut range = [0, self.rows.len().try_into().unwrap(), 0, 0];
        let mut row = [0; 6];
        loop {
            match k::ga_probe(id, bit.into(), &row, &mut range, &mut answer).unwrap() {
                1 => row = words(&self.rows[range[2] as usize]),
                0 => return answer,
                _ => panic!("{}", message(802, id, bit)),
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
        code @ (800 | 801) => Err(Fragment::new(
            message(code, id[0], 0),
            if code == 800 { "E0800" } else { "E0801" },
            vec![id[0].into()],
        )),
        _ => unreachable!(),
    }
}
pub(crate) fn fact(v: &[u64]) -> Fact {
    Fact {
        handle: v[0],
        asked: v[1] as _,
        frames: v[2] as _,
        width: v[3] as _,
        height: v[4] as _,
        ticks: v[5] as _,
    }
}
pub(crate) fn from_words(v: &[u64]) -> Facts {
    Facts {
        rows: v.chunks_exact(6).map(fact).collect(),
    }
}
fn message(code: u32, id: u64, bit: u8) -> String {
    let mut text = [0; 192];
    let n = k::ga_fact_error(code, bit.into(), id, cfg!(debug_assertions), &mut text).unwrap();
    String::from_utf8(text[..n as usize].to_vec()).unwrap()
}
