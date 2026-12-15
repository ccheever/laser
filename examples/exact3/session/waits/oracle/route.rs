// Safe projection of the two regions supplied by K core-route. No route
// parser, metadata calculation or redirect policy lives in this adapter.
pub mod routes {
    use super::{route_columns::Wire, Plan};
    use exact_plan_observe::redirect as k;
    pub struct Routes {
        pub(super) wire: Wire,
        pub(super) heap: Vec<u32>,
    }
    impl Routes {
        pub fn new(p: &Plan) -> Result<Self, String> {
            let wire = Wire::plan(p)?;
            let mut heap = vec![0; 4096];
            loop {
                let err = k::cr_new(&wire.0, &mut heap).unwrap();
                if heap[5] == 0 {
                    heap.truncate(heap[4] as usize);
                    let routes = Self { wire, heap };
                    return if err == 0 {
                        Ok(routes)
                    } else {
                        Err(routes.text(err))
                    };
                }
                heap.resize(heap.len() * 2, 0);
            }
        }
        pub(super) fn list(&self, key: u32) -> &[u32] {
            let i = key as usize;
            let base = self.heap[i + 2] as usize;
            &self.heap[base..base + self.heap[i + 1] as usize]
        }
        pub(super) fn text(&self, key: u32) -> String {
            String::from_utf8(self.list(key).iter().map(|&x| x as u8).collect()).unwrap()
        }
        pub(super) fn field(&self, row: u32, key: &str) -> u32 {
            self.list(row)
                .chunks_exact(2)
                .find(|pair| self.text(pair[0]) == key)
                .map_or(0, |p| p[1])
        }
    }
}

fn table_bytes(r: &routes::Routes) -> Vec<u8> {
    let number = |x: u32| Value::Number(x as f64);
    let list = |id| Value::list(r.list(id).iter().map(|&k| Value::str(&r.text(k))).collect());
    let rows = r
        .list(r.list(r.heap[8])[0])
        .iter()
        .map(|&row| {
            let field = |k| r.field(row, k);
            let parent = field("parent");
            let pages = field("allowed_values");
            Value::record(vec![
                Value::str(&r.text(field("name"))),
                Value::str(&r.text(field("pattern"))),
                number(if parent == 0 {
                    0
                } else {
                    1 + r.heap[parent as usize + 1]
                }),
                number((r.heap[field("tab") as usize] == 5) as u32),
                number((r.heap[field("notfound") as usize] == 5) as u32),
                if pages == 0 { number(0) } else { list(pages) },
            ])
        })
        .collect();
    let mut fields = vec![
        Value::list(rows),
        list(r.heap[9]),
        number(0),
        list(r.heap[6]),
    ];
    if r.wire.0[38] != r.wire.0[39] {
        fields.push(number(1))
    }
    seq(&fields)
}

fn resolve(r: &routes::Routes, raw: &str) -> Value {
    let mut a = vec![0; 4096 + 2 * r.wire.0.len() + 16 * raw.len()];
    loop {
        let i =
            exact_plan_observe::redirect::cr_canonical(&r.wire.0, raw.as_bytes(), 7, b"", &mut a)
                .unwrap() as usize;
        if a[1] == 0 {
            let bytes = a[i + 1..i + 1 + a[i] as usize]
                .iter()
                .map(|v| *v as u8)
                .collect::<Vec<_>>();
            return Value::str(std::str::from_utf8(&bytes).unwrap());
        }
        a.resize(a.len() * 2, 0);
    }
}
