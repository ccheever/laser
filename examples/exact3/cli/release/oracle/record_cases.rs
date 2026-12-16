use exact_session_host::BuildRecord;
use serde_json::json;

fn record(i: usize) -> BuildRecord {
    serde_json::from_value(json!({
        "target": "⚡\\web","key":"λ","previous_key":null,
        "steps":[{"name":"publication","inputs":[], "status":"rebuilt"}],
        "publication":{"selection":{},"cache_key":"quote\"","executable_bytes":u64::MAX,
            "bundle_bytes":0,"reinstalled":true,
            "plan_replaced_in_place":{"file":"q\n","range":if i==1 {Some([0,3,7,u32::MAX])} else {None}}}
    })).unwrap()
}

fn main() {
    for i in 0..2 {
        println!("{}", serde_json::to_string(&record(i)).unwrap());
    }
}
