use exact_data_seam::{DataError, DataSource, Value};
use exact_engine_api::Reply;
use std::{hint::black_box, time::Instant};
struct Echo;
impl DataSource for Echo {
    fn query(&mut self, _: &str, args: &[Value]) -> Result<Value, DataError> {
        Ok(Value::list(args.to_vec()))
    }
}
mod linked {
    use super::*;
    use exact_engine_api::{CallFailure, CallFailureKind};
    use std::panic::{catch_unwind, AssertUnwindSafe};
    include!(concat!(env!("K_ABI"), "/carrier.rs"));
    include!(concat!(env!("K_ABI"), "/adapter.inc"));
}
fn sample(k: bool) -> (u128, u64) {
    let args = Value::list(vec![]).to_bytes();
    let mut rust = exact_engine_carrier::Adapter(Echo);
    let mut port = linked::Adapter(Echo);
    let mut sum = 0;
    let start = Instant::now();
    for _ in 0..50000 {
        let input = black_box(args.as_slice());
        let reply = if k {
            port.answer("echo", input)
        } else {
            rust.answer("echo", input)
        };
        let Reply::Called(Ok(bytes)) = reply else {
            unreachable!()
        };
        assert_eq!(bytes, args);
        sum += bytes.len() as u64;
    }
    (start.elapsed().as_nanos(), sum)
}
fn main() {
    println!("Adapter empty list echo 50000 calls, Rust ns, K adapter ns, checksum");
    for i in 0..9 {
        let (r, k) = if i % 2 == 0 {
            (sample(false), sample(true))
        } else {
            let k = sample(true);
            (sample(false), k)
        };
        assert_eq!(r.1, k.1);
        println!("{} {} {}", r.0, k.0, r.1);
    }
}
