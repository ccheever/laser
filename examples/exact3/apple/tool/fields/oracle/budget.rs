use serde_json::{json, Value};
include!("budget.inc");

fn observe(rows: &[Value], turns: u64) -> bool {
    let flat: Vec<u64> = rows.iter().flat_map(|v|
        ["field-viewport-resize", "publication-attempt"].map(|k|
            v["work"][k].as_u64().unwrap_or(0))).collect();
    let result = std::panic::catch_unwind(|| within_take_budget(rows, turns));
    let status = result.map(u32::from).unwrap_or(3);
    println!("{}", json!(["budget",flat,turns,cfg!(overflow_checks_on),status]));
    status == 1
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    only_a_measured_resize_allows_an_extra_take_and_acknowledgement();
    let step = |r: u64, t: u64| json!({"work":{"field-viewport-resize":r,"publication-attempt":t}});
    observe(&[], 0);
    observe(&[step(1, 9)], 0);
    observe(&[step(0, 1), json!({"work":{"publication-attempt":-1}})], 0);
    let m = u64::MAX;
    for (r,t,a,b,n) in [(m,0,1,0,0),(0,m,0,1,0),(m,0,0,0,1),(0,0,0,0,m/2+1),
                         (0,m-1,0,0,m/2),(0,m,0,0,m/2),(0,1,1,1,0),(1,2,1,3,0)] {
        observe(&[Value::Null,step(r,t),step(a,b)], n);
    }
    let mut seed = 0x1177010u64;
    for n in 0..32 {
        let mut rows = vec![step(91, 802)];
        for _ in 0..n%7 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            rows.push(step(seed % 4, (seed >> 16) % 13));
        }
        observe(&rows,n%3);
    }
}
