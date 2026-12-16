// Injected only into the scratch negative-control builds. Preserve the
// outermost call so warnings and send_assigned are independent entries.
use std::cell::Cell;
use std::collections::HashMap;
use std::sync::OnceLock;

thread_local!(static ENTRY: Cell<&'static str> = const { Cell::new("") });
pub struct Guard(&'static str);
pub fn enter(name: &'static str) -> Guard {
    let old = ENTRY.get();
    if old.is_empty() {
        ENTRY.set(name);
    }
    Guard(old)
}
impl Drop for Guard {
    fn drop(&mut self) {
        ENTRY.set(self.0);
    }
}

// Answers from this run's unmodified Rust process. Decode by both
// operation and complete argument bytes, independent of call order.
fn stock(op: u32, input: &[u8]) -> Vec<u8> {
    type Answers = HashMap<(u32, Vec<u8>), Vec<u8>>;
    static TABLE: OnceLock<Answers> = OnceLock::new();
    fn bytes(hex: &str) -> Vec<u8> {
        (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect()
    }
    let table = TABLE.get_or_init(|| {
        std::fs::read_to_string(std::env::var_os("CA_REFERENCE").unwrap())
            .unwrap()
            .lines()
            .map(|line| {
                let mut fields = line.split(':');
                let op = fields.next().unwrap().parse().unwrap();
                (
                    (op, bytes(fields.next().unwrap())),
                    bytes(fields.next().unwrap()),
                )
            })
            .collect()
    });
    table[&(op, input.to_vec())].clone()
}

pub static SELECTED: OnceLock<&'static str> = OnceLock::new();

pub fn control(op: u32, input: &[u8], result: &mut Vec<u8>) {
    let name = ENTRY.get();
    if name != *SELECTED.get().unwrap() || name.is_empty() {
        return;
    }
    if std::env::var_os("CA_POISON").is_some() {
        eprintln!("POISON {name}");
        if op <= 9 || matches!(op, 11 | 12 | 15 | 16) {
            *result = b"analyze-handler-arity\0\0\0\0\0changed\0".to_vec();
        } else {
            result.clear();
        }
    }
    if std::env::var_os("CA_RETURN_STOCK").is_some() {
        *result = stock(op, input);
        eprintln!("RUST {name}");
    }
}
