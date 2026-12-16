// The sibling owns expansion of pages and the escape redirect shape.
// K returns one unpublished sample, filename, and manifest disposition.
type RouteError = Box<exact_diag::Diagnostic>;

fn publication_row(plan:&Plan,index:usize,route:&exact_plan::RoutesRow,literal:bool,exact:bool)
    ->Result<(String,String,u32),RouteError>{
    let pattern=plan.str(route.pattern);
    let flags=bits(&[literal,exact,route.notfound,route.render==exact_plan::RenderPolicy::Build,
        !plan.str(route.pages).is_empty(),!literal&&route.notfound&&joined(plan)]);
    let mut text=String::new();
    let mut offsets=vec![0];
    if route.notfound {
        for r in &plan.routes {
            if !literal||!r.notfound {
                text.push_str(plan.str(r.pattern));
                offsets.push(text.len().try_into().unwrap());
            }
        }
    }
    let mut meta=[0;2];
    let mut s=k::write("publication",2*pattern.len()+64,|dst|
        k::web_routing_publication(flags,index.try_into().unwrap(),pattern.as_bytes(),text.as_bytes(),&offsets,&mut meta,dst))
        .map_err(|err|->RouteError{match err {
            -4=>refusal(STATIC,"Authored notfound route needs build-time rendering",
                "Declare notfound with render=build and a static view").into(),
            -5=>refusal(STATIC,format!("Route {pattern} needs request-time route enumeration"),
                "Declare a literal path with render=build").into(),
            -6=>crate::static_pages::refuse_external_pages(pattern,"needs page enumeration",
                "Use a pure compile-time `pages=` expression or one shell document per route pattern"),
            -7=>refusal(STATIC,format!("Route {pattern} needs a pattern-capable host"),
                "Deploy this publication to a host that reads routes.json").into(),
            _=>panic!("unexpected publication packet error {err}"),
        }})?;
    let file=s.split_off(meta[0] as usize);
    Ok((s,file,meta[1]))
}

pub(crate) fn literal_documents(plan:&Plan)->Result<Vec<(String,String)>,RouteError>{
    if plan.routes.is_empty(){return Ok(vec![("/".into(),"index.html".into())])}
    let mut docs=Vec::new();
    let (mut files,mut ends,mut added)=(String::new(),vec![0],0);
    for (i,r) in plan.routes.iter().enumerate(){
        if !r.notfound&&crate::static_pages::is_static_pages_route(plan,r){
            crate::static_pages::push_static_documents(plan,r,&mut docs,None)?;
            continue;
        }
        let (sample,file,kind)=publication_row(plan,i,r,true,false)?;
        // Append newly expanded page files once. K performs the lookup.
        for (_,prior) in &docs[added..] {
            files.push_str(prior);
            ends.push(files.len().try_into().unwrap());
        }
        added=docs.len();
        let duplicate=k::web_routing_duplicate(file.as_bytes(),files.as_bytes(),&ends).unwrap();
        assert!(duplicate>=0);
        if duplicate!=0 {
            if kind==3 {return Err(refusal(crate::diagnostic::INPUT,"The notfound route repeats an output","Declare one notfound route").into())}
            return Err(refusal(crate::diagnostic::INPUT,format!("Route {sample} repeats an output"),"Give each route a unique path").into())
        }
        docs.push((sample,file));
    }
    Ok(docs)
}

fn manifest(redirect:bool,status:u32,pattern:&str,target:&str,map:&str)->String{
    k::write("manifest",pattern.len()+target.len()+map.len()+80,|dst|
        k::web_routing_manifest(redirect as u8,status,pattern.as_bytes(),target.as_bytes(),map.as_bytes(),dst)).unwrap()
}

pub(crate) fn documents(plan:&Plan,exact_paths:bool)->DocumentResult {
    let mut docs=Vec::new();
    let mut shells=BTreeSet::new();
    let mut rows=Vec::new();
    for (i,r) in plan.routes.iter().enumerate(){
        if crate::static_pages::is_static_pages_route(plan,r){
            let mut values=Vec::new();
            crate::static_pages::push_static_documents(plan,r,&mut docs,Some(&mut values))?;
            rows.extend(values.iter().map(ToString::to_string));
            continue;
        }
        let (sample,file,kind)=publication_row(plan,i,r,false,exact_paths)?;
        let pattern=plan.str(r.pattern);
        match kind {
            1=>{shells.insert(file.clone());}
            2=>rows.push(crate::static_pages::literal_escape_redirect_row(pattern,&file).to_string()),
            _=>{}
        }
        if kind!=3 {rows.push(manifest(false,0,pattern,&file,""))}
        docs.push((sample,file));
    }
    for rd in &plan.redirects {
        if let Some(target)=plan.routes.get(rd.to_route.0 as usize){
            rows.push(manifest(true,rd.status as u32,plan.str(rd.from_pattern),plan.str(target.pattern),plan.str(rd.param_map)));
        }
    }
    Ok((docs,manifest_json(&rows),shells))
}
