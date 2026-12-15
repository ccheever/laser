use crate::census::Census;
use std::io::Write;

#[test]
fn harvest_web_census() {
    let mut vectors = std::fs::File::create(std::env::var_os("WEB_VECTORS").unwrap()).unwrap();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let feed = contract::compile_path(&root.join("apps/web-fixture/feed/app.contract")).unwrap();
    accounting(&mut vectors, &feed);
    admission_vectors(&mut vectors, &feed);
    refusal_vectors(&mut vectors);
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

fn admission_vectors(file: &mut std::fs::File, feed: &exact_plan::Plan) {
    use crate::admission;
    let plan = crate::plan::Plan::new(feed);
    let mut edges = Vec::new();
    let parent = |v: Option<exact_plan::NodesId>| v.map_or(0, |x| 1+x.0);
    let arm = |v: Option<exact_plan::ArmsId>| v.map_or(0, |x| 1+x.0+plan.nodes.len() as u32);
    for node in plan.nodes.iter() {
        edges.extend_from_slice(&parent(node.parent).to_le_bytes());
        edges.extend_from_slice(&arm(node.arm).to_le_bytes());
        edges.push(0);
    }
    for row in plan.arms.iter() {
        let r = &plan.regions[row.region.0 as usize];
        edges.extend_from_slice(&parent(r.parent).to_le_bytes());
        edges.extend_from_slice(&arm(r.arm).to_le_bytes());
        edges.push(u8::from(r.kind==exact_plan::RegionKind::Each));
    }
    for n in plan.nodes.iter() {
        writeln!(file,"region\t{}\t{}\t{}\t{}",hex(&edges),parent(n.parent),arm(n.arm),
            u8::from(admission::repeated(&plan,n.parent,n.arm))).unwrap();
    }
    let temp = tempfile::tempdir().unwrap();
    let entry = temp.path().join("app.contract");
    let text="é\nnext\n";
    std::fs::write(&entry,text).unwrap();
    for (id,msg) in [
        ("target-account-unsupported","unsupported".to_owned()),
        ("target-account-unsupported",format!("bad. {}",contract::WEB_FIX)),
        ("target-account-unsupported",format!(". {}",contract::WEB_PATHS)),
        ("target-account-unsupported",format!("a. {}.",contract::WEB_PATHS)),
        ("app-auth-required","missing for name for α".into()),
        ("app-auth-required","abc".into()),
        ("app-auth-required"," for ".into()),
    ] {
        let err=contract::CompileError { pass:"target",id:id.into(),message:msg.clone(),span:Default::default(),file:None };
        let d=admission::compile_refusal(err,&entry,temp.path());
        let fix=if d.fixes[0].title==contract::WEB_FIX {1} else {assert_eq!(d.fixes[0].title,contract::WEB_PATHS);2};
        writeln!(file,"compile\t{id}\t{}\t{}\t{}\t{fix}\t{}",hex(msg.as_bytes()),
            hex(contract::WEB_FIX.as_bytes()),hex(contract::WEB_PATHS.as_bytes()),hex(d.message.as_bytes())).unwrap();
    }
    for name in ["", "auth", "`service`", "Ω"] {
        let answer=admission::account_refusal(name,None);
        writeln!(file,"account\t{}\t{}",hex(name.as_bytes()),hex(answer.message.as_bytes())).unwrap();
    }
    let mut words=vec!["","a","z","0","a0","a9","a:","a/","0a","a-0","a-a","a--b","a-","A","α","x","hidden","head","head-title","head-status","head-description","head-extra","control-blank","window-item","accept","wrap-flow","exact","exact-foo","exactly","bitmap","bitmap-a","bitmapz","symbol","symbol-fill","symbolic","x-scrub","world-pressed","route-frame","tone","something-long"];
    words.extend(contract_lower::part_colors::COLORS.iter().map(|x| x.1));
    words.extend(contract_lower::dataset::PAINT_PARTS.iter().map(|x| x.1));
    for word in words {
        let manifest=serde_json::json!({"data":[1,null,"tone",word,"a"]});
        let msg=admission::authored_data(&manifest).err().map(|d| d.message).unwrap_or_default();
        writeln!(file,"data\t{}\t{}",hex(word.as_bytes()),hex(msg.as_bytes())).unwrap();
    }
    for sites in [vec![],vec![0],vec![1],vec![0,0,1]] {
        for keep in [true,false] {
            let mut c=Census::default();
            c.keep_omitted_style_reader=keep;
            for &s in &sites {
                c.sites.push(if s==0 {serde_json::json!({})} else {serde_json::json!({"origins":{"omitted":null}})});
            }
            writeln!(file,"omitted\t{keep}\t{}\t{}",hex(&sites),c.uses_omitted_style_reader()).unwrap();
        }
    }
}

fn refusal_vectors(file: &mut std::fs::File) {
    let mut c=Census::default();
    let rows=[("node:9","q"),("node:10","z"),("node:10","a"),("node:10","a"),("α","α"),("",""),("node:9","q")];
    let mut bytes=Vec::new();
    for (site,message) in rows {
        c.refuse(site,message);
        let mut row=Vec::new();
        event(&mut row,0,site,message);
        row.splice(9..9,[0;8]);
        bytes.extend_from_slice(&row);
    }
    let order:Vec<String>=c.refusals.keys().map(|(s,m,_)| rows.iter().position(|(site,message)|s==site && m==message).unwrap().to_string()).collect();
    writeln!(file,"refuse\t{}\t{}",hex(&bytes),order.join(",")).unwrap();
}
