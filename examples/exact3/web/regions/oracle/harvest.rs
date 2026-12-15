#[cfg(test)]
#[test]
fn web_regions_harvest() {
    use serde_json::json;
    let mut cases = vec![];
    let custom="/*fallback{*/α/*integrity{*/Y/*}else{*/N/*}integrity*//*}else{*/β/*}fallback*//*single{*/s/*}else{*/d/*}single*//*redirect{*/r/*}else{*/x/*}redirect*//*aliases{*/a/*}else{*/m/*}aliases*/";
    for flags in 0u32..32 {
        let has=|bit:u32| flags&bit!=0;
        cases.push(json!(["custom",custom,flags,loader_template(custom,has(1),has(2),has(4),has(8),has(16))]));
    }
    let tests=vec![
        vec![],
        vec![[json!("</script>-->"),json!("a\nπ\u{2028}"),json!(false)]],
        vec![[json!(null),json!(true),json!(false)],[json!(u64::MAX),json!(i64::MIN),json!(1.25)]],
        vec![[json!({"a":[[],{},{"b":"π"}],"c":1}),json!([3,-4,1.5e-8]),json!({"":"<"})]],
    ];
    for values in tests {
        cases.push(json!(["values",values,quote_rows(&values)]));
    }
    let slots=["data","source","kernel","redirects","hints"];
    let mut text=String::new();
    for (i,key) in slots.iter().enumerate() {
        let error=loader_from(&text,"","","",Some(""),true).unwrap_err();
        cases.push(json!(["diagnostic",i+1,error]));
        text.push_str(&format!("/*region.{key}*/"));
    }
    for press in [false,true] {
        for flags in 0u32..64 {
            let has=|bit:u32| flags&bit!=0;
            let rows=PressRows {
                aliases:has(2),single:has(4),sources:Default::default(),
                manifest:"const rows=['π'];".into()
            };
            let output=loader("a\"<-->\u{2028}","const full=[];","hint();",press.then_some(&rows),
                              has(1),has(8),has(32),has(16),"capture();").unwrap();
            cases.push(json!(["boot",press,flags,output]));
            if flags<32 {
                cases.push(json!(["template",press,flags,loader_template(
                    if press {PRESS_LOADER} else {LOADER},has(1),has(2),has(4),has(8),has(16))]));
            }
        }
    }
    for path in ["","regions/","regions/a-b_c.js","regions/regions/-.js.js","..//π.js","x.js/","regions/a--><\u{2029}.js"] {
        cases.push(json!(["sri",path,sri_of(path),cold::verified(path),continuation_declaration(path)]));
    }
    for shells in [0,7,8,9] {
        for (docs,routes) in [(0,0),(1,8190),(1,8191),(8,1021),(8,1022),(8,1023),(65536,65536)] {
            cases.push(json!(["share",shells,docs,routes,share_url(shells,docs,routes)]));
        }
    }
    for path in ["","a","a/b","a/b/","a/c","a/b/c","a/bb","a/bb/c","A/b","α"] {
        for file in ["a","a/b","a/b/","a/c","a/bb","a/b/c","α/x"] {
            let a=Files::from([(path.into(),vec![])]);
            let b=Files::from([(file.into(),vec![])]);
            cases.push(json!(["overlap",path,file,literal::overlaps(&a,&b)]));
        }
    }
    for path in ["","regions/abc.js","π/</script>","/","a//b"] {
        for text in ["", "f();", "const x='a-->';", "é"] {
            let integrity=BTreeMap::from([("name",path.to_string())]);
            let raw=serde_json::to_string(&integrity).unwrap();
            for optional in [None,Some(text)] {
                cases.push(json!(["module",path,raw,optional,cold::module("prelude;",path,&integrity,optional)]));
            }
            cases.push(json!(["view",text,literal::continuation_view(text)]));
        }
    }
    for raw in ["","a","</script>","café","long string".repeat(100).as_str()] {
        let mut files=Files::new();
        cases.push(json!(["chunk",raw,chunk(&mut files,raw)]));
        for module in [None,Some(raw)] {
            let mut integrity=BTreeMap::new();
            if raw!="" {
                integrity.insert("/regions/key".to_string(),raw.to_string());
                integrity.insert(raw.to_string(),"value".to_string());
            }
            let map=cold::Map::new(&integrity,module);
            let mut maps=Default::default();
            map.attach(&mut maps,"index",0);
            cases.push(json!(["map",integrity,module,map.markup,maps["index"].1]));
        }
    }
    let source="const view=()=>[]";
    let head=crate::expr::SCRIPT_START;
    let first=head.len()+"A;B;const view=".len();
    let last=first+"()=>[]".len();
    let script=format!("{head}A;B;{source};function commitView(){{patch(r,prepared);routeCommit();}}}})();</script>");
    for flags in [0,1,2,4,8,16,32,61,62] {
        let document=Document{
            activation:0..script.len(),shape_bytes:0,cold:Default::default(),rebind_controls:flags&16!=0,
            view:first..last,edits:vec![Edit::at(head.len()+2,"B",None),Edit::covering(head.len(),"A"),Edit::route_url(last)],
            sites:Default::default(),covered:false,pattern_shell:false,deferred_href:false,draft:None,own_selection:false,early_controls:flags&32!=0
        };
        let handoff=Handoff{literal_build:flags&1!=0,redirects:flags&2!=0,timers:flags&4!=0,
            keep_covering:flags&8!=0,covering:flags&8==0,tabpanel_covering:flags&16!=0,route_url:"url;",paths:"{}"};
        let cover=crate::output::covering_script_if(handoff.covering,handoff.tabpanel_covering);
        let js=continuation(&script,&document,"const view=newView","live",handoff,false).unwrap();
        cases.push(json!(["continuation",flags,script,head.len(),first,last,cover,js]));
    }
    for text in ["","routeInput(destination,owner);","routeInput(destination,owner);routeInput(destination,owner);","prefix routeInput(destination,owner);"] {
        let needle="routeInput(destination,owner);";
        let edit=Edit::template(0,text,needle,"elsewhere();");
        cases.push(json!(["edit",text,needle,edit.map(|e|e.range.start as i64).unwrap_or(-3)]));
    }
    let inputs=include_str!("scalar_region_tests.rs");
    for source in inputs.split("let source = r#\"").skip(1).map(|s|s.split("\"#;").next().unwrap()) {
        let compiled=contract::compile(source).unwrap();
        let plan=Plan::new(&compiled);
        let runner=projection::boot(compiled.clone(),"/").unwrap();
        let table=plan.routes.iter().map(|r|{
            let pattern=plan.str(r.pattern);
            (r.parent.map_or(0,|p|p.0+1),r.notfound as u32 | (r.tab as u32)<<1,
             plan.str(r.name),pattern,exact_location::url::canonical(pattern))
        }).collect::<Vec<_>>();
        for index in 0..table.len() {
            let mut script=cold::ColdScript::inline(String::new());
            cold::attach_stack(&plan,index,None,&mut script,true,false).unwrap();
            cases.push(json!(["stack",index,table,script.code]));
        }
        let router=plan.router.map_or(u32::MAX,|v|v.0);
        let slots=plan.slots.iter().map(|s| {
            let literal=exact_plan::bytecode::is_literal(&plan,plan.code(s.init));
            (s.owner.is_some() as u8) | (s.persist as u8)<<1 | (literal as u8)<<2 | (plan.type_(s.ty).kind as u8)<<3
        }).collect::<Vec<_>>();
        let routes=plan.routes.iter().map(|r| r.render as u8 | (r.notfound as u8)<<7).collect::<Vec<_>>();
        cases.push(json!(["eligible",router,slots,routes,eligible(&plan),data_eligible(&plan),supports_deferred_regions(&plan)]));
        let paths="{}";
        let rows=plan.routes.iter().map(|r| [serde_json::json!(plan.str(r.name)),serde_json::json!(plan.str(r.pattern)),serde_json::json!(r.notfound)]).collect::<Vec<_>>();
        cases.push(json!(["rows",rows,format!("const regionPaths={paths},regionRows={};",quote_rows(&rows))]));
        for code in codes(&plan) {
            let direct=exact_plan::bytecode::instructions(plan.code(code)).flatten().collect::<Vec<_>>();
            let ops=active::walk(&plan,vec![code]);
            let wire=|ops:&[exact_plan::bytecode::Instruction]|ops.iter().flat_map(|i|[i.op as u32,i.args[0] as u32,i.pc as u32]).collect::<Vec<_>>();
            let name=direct_name_guard(&plan,code);
            let id=name.map(|_|if direct[0].op==Opcode::Str {direct[0].args[0]} else {direct[3].args[0]});
            cases.push(json!(["direct",router,wire(&direct),id]));
            cases.push(json!(["guard",router,wire(&ops),route_name_guard(&plan,code),
                ops.iter().any(|op|writes_router(&plan,op)),ops.iter().any(|op|router_operation(&plan,op)),uses_router_value(&plan,&ops)]));
        }
        let mut selected=plan.selection();
        let arms=selection(&plan,&runner);
        selected.facts.route_arms=Some(arms.clone());
        let keys=arms.keys().copied().collect::<Vec<_>>();
        let mut cache=vec![];
        for (i,row) in plan.regions.iter().enumerate() {
            let when=row.kind==RegionKind::When;
            let direct=when.then(||direct_name_guard(&plan,row.subject)).flatten();
            let other=(when && direct.is_none()).then(||route_name_guard(&plan,row.subject)).flatten();
            let empty=row.arms.iter().nth(1).is_none_or(|a|plan.children(None,Some(a))==(&[][..],&[][..]));
            cache.push(json!([row.parent.map_or(0,|p|p.0+1),row.arm.map_or(0,|a|a.0+1),
                        when,direct,other,empty,unmatched_name_guard(&selected,i as u32)]));
        }
        cases.push(json!(["cache",cache,keys,route_name(&runner).ok(),route_guard_regions(&plan),
            route_candidates(&selected,None,None),template_selection(&plan,arms),guarded_frames(&plan),
            own_selection(&plan,&runner),admit_stack_entry(&plan).is_ok(),cold::capture(&plan)]));
        let native=scalar::script(&plan,&runner,false,None,true,false);
        if let Ok(Some(js))=native {
            cases.push(json!(["scalar",source,js]));
        }
        cases.push(json!(["plan",source,eligible(&plan),data_eligible(&plan),can_defer(&plan),
                          selection(&plan,&runner),handler_count(&plan)]));
    }
    std::fs::write(std::env::var_os("REGION_OUTPUT").unwrap(),serde_json::to_vec(&cases).unwrap()).unwrap();
}
