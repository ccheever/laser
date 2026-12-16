use exact_plan::Plan;

fn name(b: &mut Vec<u8>, text: &str) {
    b.extend(u32::try_from(text.len()).unwrap().to_le_bytes());
    b.extend(text.as_bytes());
}

pub fn publish(plan: &Plan, flags: [&[bool]; 4]) -> Vec<u8> {
    let mut b = vec![0];
    b.extend(u32::try_from(plan.resources.len()).unwrap().to_le_bytes());
    for (i, r) in plan.resources.iter().enumerate() {
        b.extend(flags.map(|col| col[i] as u8));
        name(&mut b, plan.str(r.name));
    }
    b
}

pub fn request(table: &[u8], op: u8, key: &str) -> Vec<u8> {
    let mut b = vec![op];
    b.extend(&table[..4]);
    if op == 2 {
        name(&mut b, key);
    }
    b.extend(&table[4..]);
    b
}

// Record observations in provider order. K reduces them to columns.
pub struct Observations(pub Vec<u8>);
impl Observations {
    pub fn new(readers: impl Iterator<Item = bool>, n: usize) -> Self {
        let mut b = vec![0; 4];
        b.extend((n as u32).to_le_bytes());
        b.extend(readers.map(u8::from));
        Self(b)
    }
    pub fn set(&mut self, i: usize, column: u8, value: bool) {
        self.0.extend((i as u32).to_le_bytes());
        self.0.extend([column, u8::from(value)]);
    }
    pub fn request(&mut self, op: u8) -> &[u8] {
        self.0[0] = op;
        &self.0
    }
}
pub fn rows(plan: &Plan, flags: &[u8]) -> Vec<u8> {
    let mut b = vec![0];
    b.extend((plan.resources.len() as u32).to_le_bytes());
    for (r, columns) in plan.resources.iter().zip(flags.chunks_exact(4)) {
        b.extend_from_slice(columns);
        name(&mut b, plan.str(r.name));
    }
    b
}
