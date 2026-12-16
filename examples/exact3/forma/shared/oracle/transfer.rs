// Real public calls supply the transfer provider replies. Row vectors
// use Debug only for lossless equality in the test, never as a K ABI.
use exact_forma::{check, export, import::{self, dtcg, Import}, Vocab};
use serde_json::{json, Value};

fn record(input: &Import) -> Value {
    let c = &input.counted;
    json!([
        format!("{:?}",input.ops), format!("{:?}",input.offers),
        format!("{:?}",input.unmapped), [c.source,c.mapped,c.reported],
        format!("{:?}",input.dials), format!("{:?}",input.pins),
        &input.notes,
    ])
}

fn main() {
    let vocabulary = Vocab::default();
    let text = "forma app\ntheme\n  ink = #112233\n";
    let f = check(text, &vocabulary).unwrap();
    let exported = export::dtcg(&f, &vocabulary).unwrap();
    let mut edited: Value = serde_json::from_str(&exported).unwrap();
    for trees in edited["modifiers"]["mode"]["contexts"].as_object_mut().unwrap().values_mut() {
        trees[0]["ink"]["$value"] =
            json!({"colorSpace":"srgb","components":[1.0,0.0,0.0],"hex":"#ff0000"});
    }
    let incoming = serde_json::to_string(&edited).unwrap();
    let explicit = export::reimport_against(&incoming, Some(&exported), &[], text, &vocabulary).unwrap();
    let kept = export::reimport_against(&incoming, None, std::slice::from_ref(&exported), text, &vocabulary).unwrap();
    let fresh = export::reimport_against(&incoming, None, &[], text, &vocabulary).unwrap();
    assert_eq!(explicit, kept);
    assert_eq!(explicit, fresh);
    assert_eq!(explicit.ops.len(), 1);
    let tokens = r#"{"pad":{"$type":"dimension","$value":{"value":12,"unit":"px"}}}"#;
    let files = vec![("theme.json".to_owned(),tokens.to_owned())];
    let ordinary = dtcg::import_with(&files, "ui", &f.design, &vocabulary).unwrap();
    let pencildoc = r##"{"version":"2.21","variables":{"fill":{"type":"color","value":"#334455"}}}"##;
    let pen = dtcg::pen::import_with("ui.pen", pencildoc, "p", &f.design, &vocabulary).unwrap();
    assert!(!ordinary.ops.is_empty() && !pen.ops.is_empty());
    let marks = import::marks_of(text, &pen.ops, &vocabulary)
        .map(|(d,p)| [format!("{d:?}"),format!("{p:?}")]);
    println!("{}", json!({"source":text,"output":exported,"incoming":incoming,
         "files":files,"pen":pencildoc,"rows":[record(&explicit),record(&ordinary),record(&pen)],"marks":marks}));
}
