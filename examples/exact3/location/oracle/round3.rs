mod frames { include!(concat!(env!("LOC_ORACLE"), "/frames.rs")); }

fn round3(v: &mut Vectors) {
    let row = |name, pattern| Declared {name, pattern, parent:None, tab:false, notfound:false, pages:None};
    let home=row("home","/home");
    let tab=Declared {tab:true,..home.clone()};
    let detail=row("detail","/detail");
    let missing=Declared {notfound:true,..row("missing","/missing")};
    let about: frames::Domain = Some(&["about"]);
    let cfg=|rows:&[Declared], domains:&[frames::Domain], params:&[&str]| frames::config(rows,domains,params,&[],&[],&[],&[]);
    // F1. Earlier default-context failure precedes both valid and invalid parents.
    for parent in [3,2] {
        let rows=[Declared {parent:Some(parent),..detail.clone()},tab.clone(),
            Declared {name:"item",parent:Some(3),..missing.clone()},
            Declared {tab:true,pages:frames::page(about),..row("page","/:slug")}];
        v.text(25,"/detail","",&cfg(&rows,&[None,None,None,about],&[]),0,canonical(&rows,&[],&[],Some("/detail")));
    }
    // F2. Capture at byte zero, even on the skipped row.
    let rows=[home.clone(),Declared {pattern:":id",..missing.clone()}];
    let url=Some("/nope");
    for (op,result) in [(25,canonical(&rows,&["id"],&[],url)),(27,canonical_with_fragment(&rows,&["id"],&[],url)),(28,canonical_typed(&rows,&["id"],&[],&[],false,url))] {
        v.text(op,"/nope","",&cfg(&rows,&[None,None],&["id"]),0,result);
    }
    // F3. A fallback can own the domain for a live row.
    let rows=[home.clone(),Declared {name:"home",pages:frames::page(about),..missing.clone()}];
    v.text(26,"","",&cfg(&rows,&[None,about],&[]),0,canonical(&rows,&[],&[],None));
    let rows=[row("page","/:slug"),row("other","/other"),Declared {name:"page",pages:frames::page(about),..missing.clone()}];
    v.text(25,"/other","",&cfg(&rows,&[None,None,about],&["slug"]),0,canonical(&rows,&["slug"],&[],Some("/other")));
    // F4. A fallback may also be an ancestor tab.
    let rows=[tab,Declared {tab:true,..row("inbox","/inbox")},Declared {tab:true,name:"inbox",..missing.clone()},Declared {parent:Some(2),..detail}];
    let raw="/detail?_context=%2Finbox";
    v.text(25,raw,"",&cfg(&rows,&[None;4],&[]),0,canonical(&rows,&[],&[],Some(raw)));
    // F5. Count bytes, not lines. Test singletons, mixed sets and no matches.
    for name in ["","a\nb","~%,|\0\r\né"] {
        let rows=[home.clone(),Declared {name,..missing.clone()}];
        for addresses in [vec!["/nope"],vec!["/nope","/home"],vec![]] {
            let raw=addresses.iter().map(|s| frames::field(s)).collect::<Vec<_>>().join("\n");
            let urls=addresses.into_iter().map(String::from).collect();
            v.binary(29,raw.as_bytes(),&cfg(&rows,&[None,None],&[]),match_route_names(&rows,&[],&[],&urls).map(frames::names));
        }
    }
    let rows=[Declared {tab:true,..row("tab1","/t1/:id")},Declared {tab:true,..row("tab2","/t2")},Declared {parent:Some(0),..row("detail","/detail/:id")}];
    v.text(25,"/detail/42","",&cfg(&rows,&[None;3],&["id"]),0,canonical(&rows,&["id"],&[],Some("/detail/42")));
    // Kill kmutate survivors in declared.lsrk (83, 160, 168, 182, 197) and model.lsrk (312).
    let old_page: frames::Domain = Some(&["old"]);
    let rows=[Declared {pages:frames::page(old_page),..row("page","/:slug")},row("other","/old"),Declared {name:"page",pages:frames::page(about),..missing.clone()}];
    v.text(25,"/old","",&cfg(&rows,&[old_page,None,about],&["slug"]),0,canonical(&rows,&["slug"],&[],Some("/old")));
    let rows=[home.clone(),missing.clone()];
    v.text(25,"/nope#frag","",&cfg(&rows,&[None,None],&[]),0,canonical(&rows,&[],&[],Some("/nope#frag")));
    v.text(27,"/nope#","",&cfg(&rows,&[None,None],&[]),0,canonical_with_fragment(&rows,&[],&[],Some("/nope#")));
    let redir=[Redirect {from_pattern:"/old",to_route:"home",param_map:&[],status:301}];
    v.text(28,"/nope","",&frames::config(&rows,&[None,None],&[],&[],&[],&redir,&[]),0,canonical_resolved(&rows,&[],&[],&[],&redir,false,Some("/nope")));
    let rows=[home.clone(),row("alpha","/alpha"),row("beta","/beta"),row("gamma","/gamma")];
    let raw=frames::field("/nope");
    let urls=std::collections::BTreeSet::from(["/nope".to_string()]);
    v.binary(29,raw.as_bytes(),&cfg(&rows,&[None;4],&[]),match_route_names(&rows,&[],&[],&urls).map(frames::names));
    let dup_params=[Param {name:"id",kind:Kind::Text,required:true}];
    let dup_routes=[Route {name:"dup",pattern:"/:id/:id",params:&dup_params,places:&[Place::Main],contexts:&[],default_context:None,outlets:&[],parent:None,presentation:Presentation::Column}];
    v.text(11,"","","dup|/:id/:id|id:0:1|M",0,Routes::new(&dup_routes).map(|_| String::new()));
}
