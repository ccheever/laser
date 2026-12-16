use super::*;
// K stores the ordered names, outcome tags, error fields and stream
// times. Only opaque JSON is loaned at the corresponding one-based slot.
#[derive(Clone, Debug)]
struct Slots<T> {
    rows: Table,
    payloads: Vec<T>,
}
impl<T> Slots<T> {
    fn new() -> Self {
        Self {
            rows: Table::default(),
            payloads: vec![],
        }
    }
    fn slot(&self, key: &[u8]) -> Option<usize> {
        let names = self.rows.call(3, &[], &[]).unwrap();
        let index = k::db_slot(&names, key).unwrap();
        (index > 0).then(|| usize::try_from(index).unwrap() - 1)
    }
    fn set(&mut self, name: String, meta: &[u8], value: T) {
        let key = name.as_bytes();
        let old = self.slot(key);
        assert!(self.rows.edit(0, key, meta));
        if let Some(index) = old {
            self.payloads[index] = value;
        } else {
            self.payloads.insert(self.slot(key).unwrap(), value);
        }
    }
    fn get(&self, name: &str) -> Option<(Vec<u8>, &T)> {
        let key = name.as_bytes();
        let meta = self.rows.call(2, key, &[])?;
        Some((meta, &self.payloads[self.slot(key).unwrap()]))
    }
}

#[derive(Clone, Debug)]
pub struct L0Interpreter {
    schema: ModuleSchema,
    names: Vec<u8>,
    overrides: Slots<Option<Json>>,
    streams: Slots<Vec<Json>>,
}
impl L0Interpreter {
    pub fn new(schema: ModuleSchema) -> Self {
        let mut names = vec![];
        for op in &schema.operations {
            put(&mut names, &op.name);
        }
        Self {
            schema,
            names,
            overrides: Slots::new(),
            streams: Slots::new(),
        }
    }
    pub fn set_override(&mut self, name: impl Into<String>, outcome: L0Outcome) {
        let (meta, value) = match outcome {
            L0Outcome::Value(v) => (vec![1], Some(v)),
            L0Outcome::Error { code, message } => {
                let mut data = vec![2];
                put(&mut data, &code);
                put(&mut data, &message);
                (data, None)
            }
            L0Outcome::Cancel => (vec![3], None),
            L0Outcome::Timeout => (vec![4], None),
        };
        self.overrides.set(name.into(), &meta, value);
    }
    pub fn set_stream_series(&mut self, name: impl Into<String>, samples: Vec<(u64, Json)>) {
        let mut times = vec![];
        let values = samples
            .into_iter()
            .map(|(t, v)| {
                times.extend(t.to_le_bytes());
                v
            })
            .collect();
        self.streams.set(name.into(), &times, values);
    }
    fn resolve(&self, op: &str, declaration: u32) -> Result<L0Outcome, String> {
        let value = self.overrides.get(op);
        let tag = value.as_ref().map_or(0, |(record, _)| u32::from(record[0]));
        match k::db_operation(&self.names, op.as_bytes(), tag, declaration).unwrap() {
            -1 => {
                let (record, payload) = value.unwrap();
                Ok(match tag {
                    1 => L0Outcome::Value(payload.as_ref().unwrap().clone()),
                    2 => {
                        let mut parts = super::store::fields(&record[1..])
                            .map(|s| std::str::from_utf8(s).unwrap().to_owned());
                        L0Outcome::Error {
                            code: parts.next().unwrap(),
                            message: parts.next().unwrap(),
                        }
                    }
                    3 => L0Outcome::Cancel,
                    4 => L0Outcome::Timeout,
                    _ => unreachable!(),
                })
            }
            0 => Err(format!(
                "unknown operation {op:?} in {}",
                self.schema.package_id
            )),
            id => Ok(L0Outcome::Value(default_value_for_type(
                &self.schema,
                &self.schema.operations[usize::try_from(id).unwrap() - 1].result,
            ))),
        }
    }
    pub fn evaluate_operation(&self, op: &str) -> Result<L0Outcome, String> {
        self.resolve(op, 0)
    }
    pub fn drain_stream_samples(&self, name: &str, since: u64, now: u64) -> Vec<Json> {
        let Some((record, samples)) = self.streams.get(name) else {
            return vec![];
        };
        let times: Vec<_> = record
            .chunks_exact(8)
            .map(|v| u64::from_le_bytes(v.try_into().unwrap()))
            .collect();
        let mut dst = vec![0; times.len()];
        let n = k::db_stream(&times, since, now, &mut dst).unwrap();
        dst[..usize::try_from(n).unwrap()]
            .iter()
            .map(|i| samples[usize::try_from(*i).unwrap()].clone())
            .collect()
    }
    pub fn emit_web_l0_module(&self) -> String {
        let mut map = Table::default();
        for (i, op) in self.schema.operations.iter().enumerate() {
            let L0Outcome::Value(v) = self.resolve(&op.name, (i + 1).try_into().unwrap()).unwrap()
            else {
                unreachable!()
            };
            map.edit(0, op.name.as_bytes(), &serde_json::to_vec(&v).unwrap());
        }
        let payload = map.call(11, &[], &[]).unwrap();
        String::from_utf8(bytes(|d| {
            k::db_web(self.schema.package_id.as_bytes(), &payload, d).unwrap()
        }))
        .unwrap()
    }
}
pub fn default_value_for_type(schema: &ModuleSchema, t: &TypeRef) -> Json {
    let input = packing::declarations(schema, t);
    let mut stack = vec![0; schema.shapes.len() + 1];
    let output = bytes(|d| k::db_values(&input, &mut stack, d).unwrap());
    let mut objects: Vec<(Map<String, Json>, String)> = Vec::new();
    for field in store::fields(&output) {
        let text = std::str::from_utf8(&field[1..]).unwrap();
        let value = match field[0] {
            b'O' => {
                objects.push(Default::default());
                continue;
            }
            b'K' => {
                objects.last_mut().unwrap().1 = text.into();
                continue;
            }
            b'C' => Json::Object(objects.pop().unwrap().0),
            b'N' => Json::Null,
            b'A' => Json::Array(vec![]),
            b'I' => Json::from(text.parse::<i64>().unwrap()),
            b'F' => Json::from(text.parse::<f64>().unwrap()),
            b'S' => Json::String(text.into()),
            b'B' => Json::Bool(false),
            _ => unreachable!(),
        };
        if let Some((map, key)) = objects.last_mut() {
            map.insert(std::mem::take(key), value);
        } else {
            return value;
        }
    }
    unreachable!()
}
