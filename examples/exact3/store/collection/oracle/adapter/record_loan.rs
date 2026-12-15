#[derive(Default)]
pub(crate) struct RecordLoan {
    pub(crate) meta: Vec<u64>,
    pub(crate) bytes: Vec<u8>,
}
impl RecordLoan {
    fn values(&mut self, values: &[Value]) {
        self.meta.push(values.len() as u64);
        for value in values {
            let (tag, bits) = match value {
                Value::Null => (0, 0),
                Value::Unsigned(n) => (1, *n),
                Value::Signed(n) => (2, *n as u64),
                Value::Number(n) => (3, n.to_bits()),
                Value::Boolean(n) => (4, *n as u64),
                Value::Text(v) => {
                    self.bytes.extend(v.as_bytes());
                    (5, v.len() as u64)
                }
                Value::Bytes(v) => {
                    self.bytes.extend(v);
                    (6, v.len() as u64)
                }
            };
            self.meta.extend([tag, bits]);
        }
    }
    pub(crate) fn row(row: &Row) -> Self {
        let mut loan = Self::default();
        loan.meta.reserve(3 + 2 * row.fields.len());
        loan.meta.extend([row.shape as u64, row.version as u64]);
        loan.values(&row.fields);
        loan
    }
    pub(crate) fn primary(data: &PrimaryRecord) -> Self {
        let mut loan = Self::default();
        loan.load(data);
        loan
    }
    pub(crate) fn load(&mut self, data: &PrimaryRecord) {
        self.meta.clear();
        self.meta.reserve(3 + 2 * data.body.fields.len());
        self.bytes.clear();
        self.meta
            .extend([data.body.shape as u64, data.body.version as u64]);
        self.values(&data.body.fields);
        let loan = self;
        loan.meta.push(data.identity.collection as u64);
        loan.values(&data.identity.key);
        loan.values(&data.position.order);
        loan.values(&data.position.key);
        loan.meta
            .extend([data.generation, data.stamp, data.apart.len() as u64]);
        for s in &data.apart {
            loan.meta.extend([
                s.slot as u64,
                s.length as u64,
                u64::from_be_bytes(s.hash[..8].try_into().unwrap()),
                u64::from_be_bytes(s.hash[8..].try_into().unwrap()),
            ]);
        }
    }
}
