// Marshal borrowed enum variants only. Keys retain the Value map's order.
// K owns punctuation, escaping, numeric spelling, envelopes and selection.
use schema_rows::schema;
use serde_json::Value;

#[derive(Default)]
struct Loan {
    nodes: Vec<u64>,
    pool: Vec<u8>,
}

impl Loan {
    fn text(&mut self, s: &str) {
        self.nodes.extend([6, s.len() as u64]);
        self.pool.extend_from_slice(s.as_bytes());
    }
    fn borrow(&mut self, v: &Value) {
        match v {
            Value::Null => self.nodes.extend([0, 0]),
            Value::Bool(b) => self.nodes.extend([1 + u64::from(*b), 0]),
            Value::Number(n) => self.nodes.extend(if let Some(u) = n.as_u64() {
                [3, u]
            } else if let Some(i) = n.as_i64() {
                [4, i as u64]
            } else {
                [5, n.as_f64().unwrap().to_bits()]
            }),
            Value::String(s) => self.text(s),
            Value::Array(a) => {
                self.nodes.extend([7, a.len() as u64]);
                for item in a {
                    self.borrow(item);
                }
            }
            Value::Object(m) => {
                self.nodes.extend([8, m.len() as u64]);
                for (key, item) in m {
                    self.text(key);
                    self.borrow(item);
                }
            }
        }
    }
}

fn compute(mode: u32, args: &[&Value]) -> u64 {
    let mut loan = Loan::default();
    for v in args {
        loan.borrow(v);
    }
    let mut n = loan
        .pool
        .len()
        .saturating_add(loan.nodes.len().saturating_mul(2))
        .saturating_add(64)
        .min(u32::MAX as usize);
    loop {
        let mut answer = [0];
        match schema::plan_schema_cells_digest(
            &loan.nodes,
            &loan.pool,
            mode,
            &mut vec![0; n],
            &mut vec![0; n],
            &mut vec![0; n],
            &mut answer,
        )
        .unwrap()
        {
            0 => return answer[0],
            1 => {
                assert!(n < u32::MAX as usize, "digest workspace overflow");
                n = n.saturating_mul(2).min(u32::MAX as usize);
            }
            status => panic!("digest refusal {status}"),
        }
    }
}

#[allow(dead_code)]
pub fn digest(v: Value) -> u64 {
    compute(0, &[&v])
}
#[allow(dead_code)]
pub fn core_abi_digest(v: Value) -> u64 {
    compute(1, &[&v])
}
pub fn table_digest(t: &Value, ops: &Value) -> u64 {
    compute(2, &[t, ops])
}
