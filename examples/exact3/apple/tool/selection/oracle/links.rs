fn link_words(v: RequiredLinks) -> [u32; 11] {
    [v.requests.map_or(0, |f| 1 + u32::from(f.classifies_accounts())),
     v.transport.is_some() as u32, v.router.is_some() as u32, v.settings.is_some() as u32,
     v.lists.map_or(0, |f| 1 + u32::from(f.has_seek())), v.canvas.is_some() as u32,
     v.format.is_some() as u32, v.geometry.is_some() as u32, v.surface_answer.is_some() as u32,
     v.keyframes.is_some() as u32, v.components.is_some() as u32]
}

fn link_record(name: &str, p: &Plan, units: &[exact_plan::Code], origin: bool, account: bool) {
    let v = views::project(p);
    let feed = |visit: &mut dyn FnMut(exact_plan::Code)| units.iter().copied().for_each(visit);
    let l = views::links(p, feed);
    let mut asked = false;
    let want = scan_required_links(p, origin, || { asked = true; account }, feed);
    println!("{}", json!({
        "rows":required_rows(&want).into_iter().map(|s| NAMES.iter().position(|&v| s==v).unwrap()).collect::<Vec<_>>(),
        "link_case":name, "asked":asked, "account":account, "origin":origin,
        "meta":l.meta, "sources":l.sources, "resources":l.resources, "slots":l.slots,
        "units":l.units, "derives":v.derives, "bindings":hex(&v.bindings), "nodes":hex(&v.nodes),
        "pool":hex(&p.code), "spans":hex(&v.spans), "text":hex(&v.text), "result":link_words(want)
    }));
}

fn link_cases(bound: &Plan) {
    use exact_plan::{Code, DerivesRow, Opcode, StrId, TypesId, SlotsId};
    origin_test::cases();
    for wall in [false,true] {
        for elapsed in [false,true] {
            for wake in [false,true] {
                let label = opener(ClockEntries { wall, elapsed, wake });
                let suffix=origin_test::suffix(ClockEntries {wall,elapsed,wake});
                println!("{}", json!({"suffix":suffix,"opener":label,"wall":wall,"elapsed":elapsed,"wake":wake}));
            }
        }
    }
    let [reply, window, seek] = include!("at_link_plans.in");
    let replied = Plan::decode(&reply).unwrap();
    // Vary one column group at a time without invalidating code ranges.
    let mut projection=bound.clone();
    projection.slots[0].persist=true;
    projection.slots[0].owner=None;
    typed_case(&projection,None);
    let mut projection=bound.clone();
    projection.format=Some(SlotsId(0));
    projection.keyframes.push(exact_plan::KeyframesRow {name:StrId(0),css:StrId(0)});
    typed_case(&projection,None);
    let mut projection=bound.clone();
    projection.nodes.to_mut()[0].node_type=NodeType::Canvas as u8;
    projection.component_defs.push(exact_plan::ComponentDefsRow {name:StrId(0),arm:exact_plan::ArmsId(0),props:Default::default()});
    typed_case(&projection,None);
    let mut projection=replied.clone();
    projection.resources[0].source=StrId(projection.strings.len() as u32);
    projection.strings.push("exactSurface");
    typed_case(&projection,None);
    for (name, p) in [("reply", replied.clone()), ("window", Plan::decode(&window).unwrap()),
                      ("row-seek", Plan::decode(&seek).unwrap())] {
        let mut units = Vec::new();
        p.each_code(&mut |c| units.push(c));
        link_record(name, &p, &units, false, p.needs_account_classification());
    }
    let credentialed = include!("at_credential.in");
    let mut active = Vec::new();
    credentialed.each_code(&mut |c| active.push(c));
    link_record("credentialed",&credentialed,&active,false,credentialed.needs_account_classification());
    for app in ["hello", "apple-list", "apple-navigation", "apple-fields", "notes"] {
        let path = exact_apple_tool::root().join(format!("apps/{app}/app.contract"));
        let p = contract::compile_path(&path).unwrap();
        let mut units = Vec::new();
        p.each_code(&mut |c| units.push(c));
        link_record(app, &p, &units, false, p.needs_account_classification());
    }
    for app in ["apps/notebook/app.contract", "contract/tests/fixtures/account/app.contract"] {
        let compiled = contract::compile_path_collection_mapped(&exact_apple_tool::root().join(app)).unwrap();
        let opened = &compiled.plan;
        let mut units = Vec::new();
        opened.plan().each_code(&mut |c| units.push(c));
        units.extend(opened.declaration().sites.iter().map(|s| s.argument));
        link_record(app, opened.plan(), &units, true, opened.needs_account_classification());
    }
    let mut p = bound.clone();
    p.slots.clear();
    p.router = None;
    p.format = None;
    p.keyframes.clear();
    p.component_defs.clear();
    p.sources.clear();
    p.fetches.clear();
    p.resources.clear();
    p.mutations.clear();
    p.derives.clear();
    p.nodes.to_mut().clear();
    p.bindings.to_mut().clear();
    p.code.to_mut().clear();
    let blank = p.clone();
    link_record("empty", &p, &[], false, true);
    let mut slot = bound.slots[0].clone();
    for (persist, owner) in [(true, Some(exact_plan::ArmsId(0))), (false, None), (true, None)] {
        slot.persist = persist;
        slot.owner = owner;
        p.slots.push(slot.clone());
        link_record("settings", &p, &[], false, false);
        link_record("origin-settings", &p, &[], true, false);
    }
    p = blank.clone();
    for active in [false,true] {
        let mut plain=bound.slots[0].clone();
        plain.owner=None;
        plain.persist=false;
        p.slots=vec![plain.clone(),plain];
        p.slots[1].persist=active;
        link_record("second-slot", &p, &[], false, false);
    }
    p = blank.clone();
    for name in ["exactTime", "exactSurface", "exactTransport", "exactTimE", "exacttransport", "EXACTSURFACE", ""] {
        let id = StrId(p.strings.len() as u32);
        p.strings.push(name);
        let mut source = replied.sources[0].clone();
        let mut resource = replied.resources[0].clone();
        source.name = id;
        resource.source = id;
        for origin in [true, false] {
            p.sources = vec![source.clone()];
            link_record("source", &p, &[], origin, true);
            p.sources.clear();
            p.resources = vec![resource.clone()];
            link_record("resource", &p, &[], origin, false);
            p.resources.clear();
        }
    }
    p = blank.clone();
    p.fetches = replied.fetches.clone();
    link_record("fetch", &p, &[], true, false);
    p = blank.clone();
    p.mutations.push(exact_plan::MutationsRow { name:StrId(0), slot:SlotsId(0), ty:TypesId(0),
        refreshes:Default::default(), then:None, mode:exact_plan::MutationMode::Newest });
    link_record("mutation", &p, &[], true, true);
    p = blank.clone();
    let zero = Code { offset:0, len:0 };
    p.sequences.push(exact_plan::SequencesRow { name:StrId(0), gated:false, gate:zero, keyed:false,
        key:zero, tracks:zero, bpm:zero, from:zero, count_in:zero, clock:zero, clock_out:zero, ended:None });
    link_record("sequence", &p, &[], false, false);
    p = blank.clone();
    p.component_defs.push(exact_plan::ComponentDefsRow { name:StrId(0), arm:exact_plan::ArmsId(0), props:Default::default() });
    link_record("component", &p, &[], false, false);
    p = blank.clone();
    p.route_windows.push(exact_plan::RouteWindowsRow { route:exact_plan::RoutesId(0), policy:0 });
    link_record("route-window", &p, &[], false, false);
    p = blank.clone();
    p.format = Some(SlotsId(0));
    p.router = Some(SlotsId(0));
    p.keyframes.push(exact_plan::KeyframesRow { name:StrId(0), css:StrId(0) });
    link_record("header", &p, &[], false, false);
    p = blank;
    let mut node = bound.nodes.get(0).unwrap();
    node.node_type = NodeType::Canvas as u8;
    p.nodes.to_mut().push(node);
    link_record("canvas", &p, &[], false, false);
    node.node_type = NodeType::List as u8;
    p.nodes.to_mut().push(node);
    let mut b = bound.bindings.get(0).unwrap();
    b.kind = BindingKind::Prop;
    for ids in [[241,0],[0,77],[241,77]] {
        *p.bindings.to_mut() = ids.map(|id| exact_plan::BindingsRow { id, ..b }).to_vec();
        link_record("reorder", &p, &[], false, false);
    }
    p.bindings.to_mut().clear();
    let scroll = p.strings.len() as u32;
    p.strings.push("scrollIntoView");
    p.strings.push("scrollIntoViews");
    p.strings.push("scrollintoview");
    let mut cases = vec![];
    for id in [0,1,2,28,29,30,31,32,33,41,42,43,44,45,48,49,50,51,52,58,59,60,255] {
        cases.push(vec![Opcode::Call as u8,id]);
    }
    cases.extend([vec![61,33,29],vec![255,33,31],vec![33],vec![33,31,255,33,50],vec![33,50,33,31],vec![33,31,0,0]]);
    for (id, count) in [(scroll,6u16),(scroll,7),(scroll,8),(scroll,263),(scroll+1,7),(scroll+2,7)] {
        let mut data = vec![Opcode::Command as u8];
        data.extend(id.to_le_bytes());
        data.extend(count.to_le_bytes());
        cases.push(data);
    }
    for (i, data) in cases.into_iter().enumerate() {
        *p.code.to_mut() = data;
        let c = Code { offset:0, len:p.code.len() as u32 };
        link_record(&format!("code-{i}"), &p, &[c], false, false);
    }
    *p.code.to_mut() = vec![255,33,29,33,31,7,0,0,0,0,40];
    let body = Code { offset:1,len:4 };
    let alias = Code { offset:5,len:6 };
    p.derives.push(DerivesRow { name:StrId(0), ty:TypesId(0), body, owner:None, unsettled:true });
    link_record("alias-after-unknown", &p, &[Code{offset:0,len:1}, alias], true, false);
    p.derives[0].unsettled=false;
    link_record("settled-alias", &p, &[alias], true, false);
}
