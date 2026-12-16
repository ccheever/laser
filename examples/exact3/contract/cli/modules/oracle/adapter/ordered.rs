// Test view of exported schema rows. Preserve every pair, in the order
// published by K, including any erroneous duplicate or out-of-order key.
#[derive(Debug)]
enum OrderedSchema {
    Text(String),
    Limit(u64),
    List(Vec<Self>),
    Object(Vec<(String, Self)>),
}

impl Doc {
    fn schema_value(&self, id: u32) -> OrderedSchema {
        let h = &self.rows[id as usize * 4..][..4];
        match (h[0], h[1]) {
            (0, 0) => OrderedSchema::Text(self.string(id)),
            (0, 2) => OrderedSchema::List(
                self.items(id)
                    .iter()
                    .map(|&x| self.schema_value(x))
                    .collect(),
            ),
            (0, 3) => {
                let pairs: Vec<_> = (0..h[3] as usize)
                    .map(|i| {
                        let pair = self.get(id, i);
                        (
                            self.string(self.get(pair, 0)),
                            self.schema_value(self.get(pair, 1)),
                        )
                    })
                    .collect();
                assert!(
                    pairs.windows(2).all(|p| p[0].0 < p[1].0),
                    "unordered typed schema keys"
                );
                OrderedSchema::Object(pairs)
            }
            (0, 4) => OrderedSchema::Limit(self.cells[h[2] as usize]),
            _ => panic!("unexpected schema row {h:?}"),
        }
    }
}

impl std::ops::Index<&str> for OrderedSchema {
    type Output = Self;
    fn index(&self, key: &str) -> &Self {
        let Self::Object(pairs) = self else {
            panic!("expected schema object")
        };
        &pairs
            .iter()
            .find(|(k, _)| k == key)
            .expect("missing schema key")
            .1
    }
}

impl PartialEq<serde_json::Value> for OrderedSchema {
    fn eq(&self, expected: &serde_json::Value) -> bool {
        use serde_json::Value;
        match (self, expected) {
            (Self::Text(a), Value::String(b)) => a == b,
            (Self::Limit(a), Value::Number(b)) => Some(*a) == b.as_u64(),
            (Self::List(a), Value::Array(b)) => {
                a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x == y)
            }
            (Self::Object(a), Value::Object(b)) => {
                a.len() == b.len() && a.iter().zip(b).all(|((k, x), (l, y))| k == l && x == y)
            }
            _ => false,
        }
    }
}
