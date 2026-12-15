use crate::census::Census;
use std::io::Write;

#[test]
fn harvest_web_census() {
    let mut vectors = std::fs::File::create(std::env::var_os("WEB_VECTORS").unwrap()).unwrap();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let feed = contract::compile_path(&root.join("apps/web-fixture/feed/app.contract")).unwrap();
    accounting(&mut vectors, &feed);
    let mut counts: Vec<u32> = feed.nodes.iter().map(|n| n.handlers.len).collect();
    counts.extend([0, 1, 2, u32::MAX]);
    let mut seed = 0x43af2291u32;
    for _ in 0..12 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        counts.push(seed);
    }
    for count in counts {
        let answer = Census::one_handler(count).err().unwrap_or_default();
        writeln!(vectors, "one\t{count}\t{answer}").unwrap();
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|x| format!("{x:02x}")).collect()
}

fn event(bytes: &mut Vec<u8>, tag: u8, key: &str, class: &str) {
    bytes.push(tag);
    bytes.extend_from_slice(&u32::try_from(key.len()).unwrap().to_le_bytes());
    bytes.extend_from_slice(&u32::try_from(class.len()).unwrap().to_le_bytes());
    bytes.extend_from_slice(key.as_bytes());
    bytes.extend_from_slice(class.as_bytes());
}

fn settlement(
    file: &mut std::fs::File, plan: &crate::plan::Plan, wanted: &[&str],
    events: &[(&str, &'static str)], live: bool, mixed: bool,
) {
    let mut c = Census::default();
    let mut bytes = Vec::new();
    c.mixed = mixed;
    for &key in wanted {
        c.want(key.into());
        event(&mut bytes, 0, key, "");
    }
    for &(key, label) in events {
        c.record(key.into(), label);
        event(&mut bytes, 1, key, label);
    }
    let mut bindings = Vec::new();
    for n in plan.nodes.iter() {
        for id in n.bindings.iter() {
            let key = format!("binding {}", id.0);
            let depends = crate::active::depends(plan, plan.binding(id).expr);
            event(&mut bytes, if depends { 3 } else { 2 }, &key, "");
            bindings.push(key);
        }
    }
    let before = c.emitted.clone();
    let message = c.finish(plan, live).err().map(|d| d.message).unwrap_or_default();
    let mut seen = std::collections::BTreeSet::new();
    let settled: Vec<u8> = bindings.iter().map(|s| {
        u8::from(!before.contains_key(s) && c.emitted.get(s).is_some_and(|v| v.contains("build")) && seen.insert(s))
    }).collect();
    writeln!(file, "finish\t{}\t{live}\t{mixed}\t{}\t{}", hex(&bytes), hex(&settled), hex(message.as_bytes())).unwrap();
}

fn accounting(file: &mut std::fs::File, feed: &exact_plan::Plan) {
    let plan = crate::plan::Plan::new(feed);
    let mut handlers = Census::default();
    let mut bytes = Vec::new();
    for key in ["handler 0", "handler 0", "handler 1", "handlerX", "another", "handler 99"] {
        let label = if key == "handler 99" {"build"} else {"script"};
        handlers.record(key.into(), label);
        event(&mut bytes, 1, key, label);
        let mask = u8::from(handlers.emitted.contains_key(key))
            + 2*u8::from(handlers.document_handlers.contains_key(key));
        writeln!(file, "record\t{}\t{mask}", hex(key.as_bytes())).unwrap();
        for count in [1,2] {
            let msg = handlers.handler_count(&plan,count).err().unwrap_or_default();
            writeln!(file, "handlers\t{}\t{count}\t{}\t{}",hex(&bytes),plan.handlers.len(),hex(msg.as_bytes())).unwrap();
        }
    }
    let empty = exact_plan::Plan::default();
    let empty = crate::plan::Plan::new(&empty);
    for mixed in [false,true] {
        for labels in [vec![],vec!["build"],vec!["script","script"],vec!["markup","script"],
                       vec!["script","markup","script"],vec!["markup","script","build","script"],
                       vec!["build","other"],vec!["markup","script","third"],vec!["",""]] {
            let events: Vec<_> = labels.into_iter().map(|label| ("α",label)).collect();
            settlement(file, &empty, &["α","α"], &events, true, mixed);
        }
        for live in [false,true] {
            settlement(file, &plan,&["binding 0","binding 16","binding 3","handler 0","resource 0"],
                       &[("binding 0","script")],live,mixed);
        }
    }
    settlement(file, &empty,&["resource 0","binding 16","property 2:href","handler 0","binding 2","binding 16",""],
               &[("other","build"),("other","script")],false,false);
    settlement(file,&empty,&[],&[],false,false);
}
