// Run the original private functions on compiled plans. Keep the plan
// decoding separate from the expected values, including count seeds.
#[test]
fn web_split_policies() {
    use serde_json::json;
    use std::{path::Path,rc::Rc};
    let mut cases=vec![];
    let temp=tempfile::tempdir().unwrap();
    let stack=temp.path().join("app.contract");
    let fixture=include_str!("data_split_tests.rs").split_once("const STACK: &str = r#\"").unwrap().1;
    std::fs::write(&stack,fixture.split_once("\"#;").unwrap().0).unwrap();
    let web=Path::new(env!("CARGO_MANIFEST_DIR"));
    for path in [stack,web.join("tests/route-loading/stack-routes/app.contract"),
                 web.join("../apps/notes/app.contract"),
                 web.join("tests/routes/scroll-ownership/tab-owned.contract")] {
        let (raw,map)=contract::compile_path_mapped_with_omissions(&path,false).unwrap();
        let mut plan=Plan::new(&raw);
        let parents=plan.routes.iter().map(|r|r.parent.map_or(u32::MAX,|id|id.0)).collect::<Vec<_>>();
        let fallback=plan.routes.iter().map(|r|r.notfound as u8).collect::<Vec<_>>();
        for i in 0..parents.len() {
            let result=chain(&plan,i).iter().map(|name|
                plan.routes.iter().position(|r|plan.str(r.name)==*name).unwrap()).collect::<Vec<_>>();
            cases.push(json!(["chain",parents,fallback,i,result]));
        }
        let mut text=String::new();
        let mut routes=vec![];
        let mut docs=vec![];
        let mut matches=vec![];
        for (i,r) in plan.routes.iter().enumerate() {
            let pages=plan.str(r.pages);
            routes.extend([r.notfound as u32,(r.render==exact_plan::RenderPolicy::Build) as u32,
                           text.len() as u32,pages.len() as u32]);
            text.push_str(pages);
            matches.push(i as u32);
            docs.extend([i as u32,r.notfound as u32,crate::static_pages::is_static_pages_route(&plan,r) as u32]);
        }
        matches.push(u32::MAX);
        docs.extend([u32::MAX,0,0]);
        cases.push(json!(["route_rows",text,routes,matches,docs]));
        for force in [false,true] {
            plan.facts.publication_work=Rc::new(crate::census::PublicationWork{
                count_data_documents:force,..Default::default()
            });
            for urls in [vec![],vec!["/"],vec!["/","/"],vec!["/","/nowhere"],vec!["/","/other"]] {
                let docs=urls.iter().map(|url|(url.to_string(),String::new())).collect::<Vec<_>>();
                let rows=urls.iter().flat_map(|url|{
                    let Some(i)=plan.route_pattern(url).or(plan.route_index().fallback()) else {
                        return [u32::MAX,0,0]
                    };
                    let row=&plan.routes[i];
                    [i as u32,row.notfound as u32,crate::static_pages::is_static_pages_route(&plan,row) as u32]
                }).collect::<Vec<_>>();
                for written in [false,true] {
                    cases.push(json!(["admitted",rows,written as u8,1,force as u8,shares(&plan,&docs,written) as u8]));
                }
                cases.push(json!(["admitted",rows,map.wrote_notfound() as u8,super::data_eligible(&plan) as u8,
                                  force as u8,admitted(&plan,&docs,&map) as u8]));
            }
        }
        for i in 0..plan.regions.len() {
            let id=exact_plan::RegionsId(i as u32);
            let Some((_,depth))=crate::route_scroll::entry_frame(&plan,id).flatten() else {continue};
            let row=plan.region(id);
            let Some(parent)=crate::route_scroll::dom_parent(&plan,row.parent,row.arm) else {continue};
            let panel=crate::output::is_tabpanel(&plan,parent.0 as usize);
            for (item,joined) in [("",false),("v",false),("π",false),("v",true)] {
                let mut scope=crate::expr::Scope::default();
                for _ in 0..=depth { scope=scope.with(Some(item.to_owned()),None,false); }
                let tab=scope.item(depth,joined).unwrap();
                let value=tab_panel_active_expr(&plan,id,&scope,joined);
                cases.push(json!(["tab",tab,panel as u8,value.unwrap_or_default()]));
            }
        }
    }
    for (runtime,path) in [("--><!---->","a->--x>-->"),("r","a->--x>-->"),("r","a->--x>->"),("r","-->"),("r","->")] {
        let routes=[("-->",path)];
        cases.push(json!(["boot",routes,runtime,boot(runtime,&routes)]));
    }
    // No angle brackets in these inputs. The UTF-8 lead byte is the
    // only reason to inspect the quoted import for line separators.
    for (runtime,name,path) in [
        ("\u{2029}\u{1}\u{1f}\u{7f}", "\u{8}\u{c}", "\"\\/"),
        ("r.js", "name", "a\u{2028}b.js"),
        ("\u{2027}\u{202a}", "name", "a\u{2026}€b.js"),
        ("r.js", "name", "a\u{2029}b.js"),
        ("\u{2028}", "name", "p.js"),
    ] {
        let routes=[(name,path)];
        cases.push(json!(["boot",routes,runtime,boot(runtime,&routes)]));
    }
    let mut seen=BTreeSet::new();
    cases.retain(|row|seen.insert(row.to_string()));
    assert!(cases.iter().any(|r|r[0]=="tab" && r[1]=="" && r[2]==1 && r[3].as_str().unwrap().len()==108));
    assert!(cases.iter().any(|r|r[0]=="chain" && r[3]==1 && r[2]==json!([0,1]) && r[4]==json!([1,0])));
    assert!(cases.contains(&json!(["admitted",[0,0,0],0,1,1,0])));
    std::fs::write(std::env::var("SPLIT_POLICIES").unwrap(),serde_json::to_vec(&cases).unwrap()).unwrap();
}
