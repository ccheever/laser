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
    // Kill kmutate survivors in restore.lsrk (75, 77): version-2 trees whose fragments sit at every depth.
    let nest=[Route {name:"root",pattern:"/",params:&[],places:&[Place::Main,Place::Outlet("side"),Place::Outlet("tail")],contexts:&[],default_context:None,outlets:&["side","tail"],parent:None,presentation:Presentation::Column}];
    let t=Routes::new(&nest).unwrap();
    let node=|outlets:&[(&str,Location)],fragment:Option<&str>| loc(&t,dest(&t,"root",&[]),None,outlets).with_fragment(fragment);
    for (top,mid,low,tail) in [(Some("top"),None,None,None),(None,Some("mid"),None,None),(None,None,Some("low"),None),(None,None,None,Some("tail")),(Some("top"),Some("mid"),Some("low"),Some("tail")),(Some("top"),None,Some("low"),None)] {
        let side=node(&[("side",node(&[],low))],mid);
        let value=node(&[("side",side),("tail",node(&[],tail))],top);
        stored(v,&t,&value.serialize(&t).unwrap());
    }
    v.round(&t,&node(&[("side",node(&[("side",node(&[],None))],None)),("tail",node(&[],None))],Some("top")));
    // Kill kmutate survivors in values.lsrk (148, 151): an explicit context replaces a declared root that is also the parent.
    let p=product();
    let item=dest(&p,"product",&[("product",Parameter::Uint(1))]);
    v.round(&p,&loc(&p,item.clone(),Some(dest(&p,"search",&[("q",text("a"))])),&[]));
    v.round(&p,&loc(&p,item.clone(),Some(dest(&p,"category",&[("category",text("c"))])),&[]));
    v.round(&p,&loc(&p,item,None,&[]));
    let base=notes_routes()[0].clone();
    let implied=[Route {places:&[Place::Main,Place::Context],..base.clone()},Route {name:"detail",pattern:"/d",contexts:&["notes"],default_context:Some("notes"),..base}];
    let t=Routes::new(&implied).unwrap();
    v.round(&t,&leaf(&t,"detail",&[]));
    // Routes::unmatched_url (op 30) had no fixed vector: both sides of each guard it reaches.
    let query=[Param {name:"q",kind:Kind::Text,required:false},Param {name:"n",kind:Kind::Uint,required:false}];
    let root=[Route {name:"root",pattern:"/",params:&query,places:&[Place::Main],contexts:&[],default_context:None,outlets:&[],parent:None,presentation:Presentation::Column}];
    let t=Routes::new(&root).unwrap();
    for s in ["/nope","/","","/a/b?q=x","/a%20b/c%2Fd?n=7&q=a+b","/a/../b","/a/./b","/..//x","/a//b","//x","/a/..//x",
        "/nope#frag","/a\\b","nope","/nope?z=1","/nope?q=1&q=2","/nope?n=x","/nope?q","/%ZZ","/%C0%AF","/nope?q=%ZZ",
        "/caf%C3%A9?q=%E6%97%A5","/nope?_context=%2F","/nope?_outlet.side=%2F","/a/b/","/nope?","/nope?n=007","/A/B?q="] {
        v.text(30,s,"",&config(&t),0,t.unmatched_url(s));
    }
    let t=Routes::new(notes_routes()).unwrap();
    for s in ["/nope","/nope?offset=1","/notes/42?offset=-3","/compose/x"] {
        v.text(30,s,"",&config(&t),0,t.unmatched_url(s));
    }
}
