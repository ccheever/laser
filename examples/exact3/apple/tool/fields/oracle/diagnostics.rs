use serde_json::{json,Value};
include!("diagnostics.inc");
fn main() {
    std::panic::set_hook(Box::new(|_|{}));
    for (seed,message) in FIELD_SEEDS {
        for fields in [json!([]),json!([null,"unrelated"]),json!(null),json!([format!("before {message} after")])] {
            let record=json!({"fields":fields});
            println!("{}",json!(["diagnostic",seed,message,fields,field_ok(seed,message,&record)]));
        }
    }
    for &seed in TRAIT_SEEDS {
        let mut all:Vec<Value>=["text","editing"].into_iter().flat_map(|kind|
            [0,1].map(|i|json!(format!("stage {i} {kind} rect changed")))).collect();
        for missing in 0..4 {
            let mut except=all.clone();
            except.remove(missing);
            let ok=std::panic::catch_unwind(||traits(seed,&except)).is_ok();
            println!("{}",json!(["traits",seed,except,ok]));
        }
        for _ in 0..=4 {
            let ok=std::panic::catch_unwind(||traits(seed,&all)).is_ok();
            println!("{}",json!(["traits",seed,all,ok]));
            all.pop();
        }
    }
}
