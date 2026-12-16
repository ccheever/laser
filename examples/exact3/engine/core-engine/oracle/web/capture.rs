use exact_core_engine::{CoreEngine, DevStyleSnapshot, HostInputs};
use exact_engine_api::{
    Engine, Measurement, Metrics, Platform, Reply, StyledPlatform, Verdict, DEFAULT_VIEWPORT,
};
use exact_plan::Plan;
use serde_json::{json, Value};
use std::collections::BTreeMap;

// WEB_OPEN

struct Snapshot {
    replies: BTreeMap<String, Vec<u8>>,
}
fn error(s: impl Into<String>) -> String { s.into() }

impl Snapshot {
    fn settle(&self, plan: &Plan, url: &str, batches: &mut Vec<Value>, verdicts: &mut Vec<u32>, failures: &mut usize) -> Result<DevStyleSnapshot, String> {
        // WEB_SETTLE
        engine.style_snapshot()
    }
}

fn main() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/web-fixture/products");
    let manifest: Value = serde_json::from_slice(&std::fs::read(dir.join("app.json")).unwrap()).unwrap();
    let app = &manifest["web"];
    let plan = contract::compile_path(&dir.join("app.contract")).unwrap();
    let (request, source) = app["snapshots"].as_object().unwrap().iter().next().unwrap();
    let original = std::fs::read_to_string(dir.join(source.as_str().unwrap())).unwrap();
    for url in app["url_states"].as_array().unwrap() {
        for (case, input) in [
            ("original",Some(original.clone())),
            ("edited",Some(original.replace("Fold box", "Fold crate"))),
            ("invalid",Some("invalid JSON".to_owned())),
            ("missing",None),
        ] {
            let replies = input.iter().map(|s| (request.clone(),s.as_bytes().to_vec())).collect();
            let (mut batches, mut verdicts, mut failed) = (Vec::new(),Vec::new(),0);
            let result = Snapshot { replies }.settle(&plan,url.as_str().unwrap(),&mut batches,&mut verdicts,&mut failed);
            let (mut roots, mut views) = (vec![],vec![]);
            let message = result.as_ref().err().cloned().unwrap_or_default();
            if let Ok(ref image) = result {
                roots = image.roots();
                let mut queue = roots.clone();
                while let Some(id) = queue.pop() {
                    let node = image.view_node(id).unwrap();
                    let children: Vec<_> = node.child_nodes().map(|row| row.id).collect();
                    queue.extend_from_slice(&children);
                    views.push((id,node.parent,image.view_site(id).map(|site|site.0),image.inactive(id),children));
                }
                views.sort_by_key(|r| r.0);
            }
            println!("{}",json!([url,case,request,input.as_ref().map(String::len),batches,verdicts,failed,message,roots,views]));
        }
    }
}
