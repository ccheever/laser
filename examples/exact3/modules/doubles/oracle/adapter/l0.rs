use super::*;
#[derive(Clone, Debug)]
pub struct L0Interpreter {
    schema: ModuleSchema,
    overrides: Table,
    streams: Table,
}
impl L0Interpreter {
    pub fn new(schema: ModuleSchema) -> Self {
        Self {
            schema,
            overrides: Default::default(),
            streams: Default::default(),
        }
    }
    pub fn set_override(&mut self, name: impl Into<String>, outcome: L0Outcome) {
        self.overrides.edit(
            0,
            name.into().as_bytes(),
            &serde_json::to_vec(&outcome).unwrap(),
        );
    }
    pub fn set_stream_series(&mut self, name: impl Into<String>, samples: Vec<(u64, Json)>) {
        self.streams.edit(
            0,
            name.into().as_bytes(),
            &serde_json::to_vec(&samples).unwrap(),
        );
    }
    pub fn evaluate_operation(&self, op: &str) -> Result<L0Outcome, String> {
        if let Some(data) = self.overrides.get(op.as_bytes()) {
            return Ok(serde_json::from_slice(&data).unwrap());
        }
        let name = self
            .schema
            .operations
            .iter()
            .find(|o| k::db_equal(o.name.as_bytes(), op.as_bytes()).unwrap())
            .ok_or_else(|| format!("unknown operation {op:?} in {}", self.schema.package_id))?;
        Ok(L0Outcome::Value(default_value_for_type(
            &self.schema,
            &name.result,
        )))
    }
    pub fn drain_stream_samples(&self, name: &str, since: u64, now: u64) -> Vec<Json> {
        let Some(data) = self.streams.get(name.as_bytes()) else {
            return vec![];
        };
        let samples: Vec<(u64, Json)> = serde_json::from_slice(&data).unwrap();
        let times: Vec<_> = samples.iter().map(|s| s.0).collect();
        let mut dst = vec![0; times.len()];
        let n = k::db_stream(&times, since, now, &mut dst).unwrap();
        dst[..n as usize]
            .iter()
            .map(|i| samples[*i as usize].1.clone())
            .collect()
    }
    pub fn emit_web_l0_module(&self) -> String {
        let mut map = Map::new();
        for op in &self.schema.operations {
            let v = match self.evaluate_operation(&op.name).unwrap() {
                L0Outcome::Value(v) => v,
                _ => default_value_for_type(&self.schema, &op.result),
            };
            map.insert(op.name.clone(), v);
        }
        let payload = serde_json::to_vec(&map).unwrap();
        String::from_utf8(bytes(|d| {
            k::db_web(self.schema.package_id.as_bytes(), &payload, d).unwrap()
        }))
        .unwrap()
    }
}
pub fn default_value_for_type(schema: &ModuleSchema, t: &TypeRef) -> Json {
    let input = packing::declarations(schema, t);
    let mut stack = vec![0; schema.shapes.len() + 1];
    serde_json::from_slice(&bytes(|d| {
        k::db_default_value_for_type(&input, &mut stack, d).unwrap()
    }))
    .unwrap()
}
