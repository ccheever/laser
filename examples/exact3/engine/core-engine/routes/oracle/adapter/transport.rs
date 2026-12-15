use exact_route::*;
use routes_k::{
    serde::de::DeserializeOwned,
    serde_json::{self, json, Value as V},
};
fn call<T: DeserializeOwned>(q: V) -> T {
    let input = serde_json::to_vec(&q).unwrap();
    let mut size = 1024 + input.len() * 24;
    loop {
        let mut dst = vec![0; size];
        let mut heap = vec![0; size];
        let n = routes_k::route::route_run(&input, &mut dst, &mut heap).unwrap();
        if n != 0 {
            return serde_json::from_slice(&dst[..n as usize]).unwrap();
        }
        size = size.checked_mul(2).unwrap();
    }
}
fn decode<T: DeserializeOwned>(v: V) -> T {
    serde_json::from_value(v).unwrap()
}
fn transition(t: &Table, r: Router, step: V) -> (Router, Option<Refusal>) {
    let mut turns: Vec<_> = call(json!({"op":"run","table":t,"router":r,"steps":[step]}));
    turns.remove(0)
}
