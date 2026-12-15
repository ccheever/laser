mod bindings;
use serde_json::{json, Value as Json};
fn k_call(data: &[u8]) -> String {
    let mut cap = 4096.max(data.len() * 8);
    loop {
        let mut bytes = vec![0; cap];
        let n =
            bindings::PREFIX_run(data, &mut vec![0; cap], &mut vec![0; cap], &mut bytes).unwrap();
        assert_ne!(
            n,
            0,
            "invalid adapter request: {}",
            String::from_utf8_lossy(data)
        );
        if n <= cap as u64 + 1 {
            bytes.truncate(n as usize - 1);
            return String::from_utf8(bytes).unwrap();
        }
        cap = cap.checked_mul(2).unwrap();
    }
}
fn forward(v: Json) -> String {
    k_call(&serde_json::to_vec(&v).unwrap())
}
