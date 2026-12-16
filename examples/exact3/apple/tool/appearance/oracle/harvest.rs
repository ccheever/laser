use exact_apple_tool::root;
use serde_json::{json, Value};
use std::fs;

include!("style.in");

fn observe(v: &Value) {
    let names = ["weight","alignment","measurement","label-measurement","text"];
    let failures = compare(v);
    let mut ordered = 0;
    for name in &failures {
        ordered = (ordered << 4) | (names.iter().position(|s| s == name).unwrap() + 1);
    }
    println!("{}", json!(["style", v, ordered, failures]));
}

fn main() {
    assert!(root().join("apple/tool/tests/text_styles.rs").is_file());
    text_style_readback_refuses_five_seeded_failures();
    let v = json!({"weight":0,"expectedWeight":0,"alignment":1,"expectedAlignment":1,
                   "kernelWidth":0,"labelWidth":0,"expectedWidth":0,"text":"é","expectedText":"é"});
    for (field, limit) in [("weight",1e-6),("alignment",0.),("kernelWidth",WIDTH_TOLERANCE),("labelWidth",WIDTH_TOLERANCE)] {
        for delta in [limit,-limit,f64::from_bits(limit.to_bits()+1),-f64::from_bits(limit.to_bits()+1)] {
            let mut row=v.clone();
            row[field]=json!(delta);
            observe(&row);
        }
    }
    for (field,value) in [("text",json!("a")),("expectedText",json!("ab")),("expectedText",Value::Null),
                          ("expectedFrameWidth",Value::Null),("expectedFrameWidth",json!(30))] {
        let mut row=v.clone();
        row[field]=value;
        observe(&row);
    }
    let mut row=v.clone();
    row["expectedFrameWidth"]=json!(2);
    row["kernelWidth"]=json!(2);
    observe(&row);
    observe(&json!({}));
    let mut seed=0x31745u32;
    for _ in 0..16 {
        let mut row=v.clone();
        for field in ["weight","alignment","kernelWidth","labelWidth","text"] {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            if seed>>31!=0 { row[field]=json!(seed); }
        }
        observe(&row);
    }
}
