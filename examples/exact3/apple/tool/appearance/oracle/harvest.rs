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
    video_contract();
    fixtures();
    observations();
    controls();
    reports();
    plain();
    census();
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
    for (text,expected) in [("aB","ab"),("é","è"),("",""),("a\0b","a\0c"),("é","é")] {
        let mut row=v.clone();
        row["text"]=json!(text);
        row["expectedText"]=json!(expected);
        observe(&row);
    }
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

include!("contract.rs");

fn video_contract() {
    for word in NEEDLES { println!("{}",json!(["contract",word,violations_of_source(word.as_bytes())])); }
    let video=fs::read_to_string(root().join("apple/video/VideoView.swift")).unwrap();
    for source in [video.clone(),video.replace("case 4:","// removed"),video.replace("case 5:","// removed"),
        NEEDLES.join("\n"),String::new()] {
        println!("{}",json!(["contract",source,violations_of_source(source.as_bytes())]));
    }
}

include!("fixtures.rs");
include!("observations.in");
include!("controls.in");
