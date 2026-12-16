#[derive(Default, Clone)]
pub(super) struct LiveFrames {
    raw: Vec<u8>,
    base: usize,
    values: Vec<Value>,
    codes: Vec<Code>,
}
impl LiveFrames {
    fn new(eval: &BakeEval) -> Self {
        Self {
            base: eval.slots.len() + eval.derives.len(),
            ..Default::default()
        }
    }
    fn call(&self, op: u32, key: u32, live: u32, extra: &[u8]) -> Vec<u8> {
        let mut b = words([op, key, 0, 0, 0, 0, 0, 0, live]);
        b.extend_from_slice(&self.raw);
        b.extend_from_slice(extra);
        invoke(cli_k::cli_bake_live, &b, b.len())
    }
    fn add(&mut self, fields: [u32; 5]) {
        let mut b = words(fields);
        b.extend(words([self.values.len() as u32, self.codes.len() as u32]));
        self.raw = self.call(3, 0, !0, &b).split_off(4);
    }
    fn pop(&mut self) {
        let data = self.call(4, 0, !0, &[]);
        let at = data.len() - 4;
        self.values.truncate(word(&self.raw, at + 20) as usize);
        self.codes.truncate(word(&self.raw, at + 24) as usize);
        self.raw = data[4..].to_vec();
    }
    fn prefix(&self, live: u32) -> Self {
        let mut copy = self.clone();
        copy.raw = self.call(3, 0, live, &[]).split_off(4);
        copy
    }
    fn query(&self, op: u32, key: u32, live: u32) -> Option<u64> {
        let d = self.call(op, key, live, &[]);
        match d.len() {
            0 => None,
            4 => Some(word(&d, 0) as u64),
            8 => Some(wide(&d, 0)),
            _ => unreachable!(),
        }
    }
    fn borrow_value(&self, op: u32, depth: u16, pc: usize, live: u32) -> Result<Value, Trap> {
        let id = self
            .query(op, depth as u32, live)
            .ok_or(Trap::BadScope { pc, depth })?;
        Ok(self.values[id as usize - self.base].clone())
    }
    fn bind(&mut self, tag: u32, key: u32, v: Value) {
        self.add([
            tag,
            key,
            (self.base + self.values.len()).try_into().unwrap(),
            0,
            0,
        ]);
        self.values.push(v);
    }
    fn arg(&mut self, key: u32, code: Code) {
        self.add([5, key, self.codes.len().try_into().unwrap(), 0, 0]);
        self.codes.push(code);
    }
    fn enter(&mut self, tag: u32, region: u32, v: Value, index: u32) {
        self.add([
            tag,
            region,
            (self.base + self.values.len()).try_into().unwrap(),
            index,
            0,
        ]);
        self.values.push(v);
    }
}
