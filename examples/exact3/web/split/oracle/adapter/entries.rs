// data_arms route_test
    let (v,routes,derives,[router,each,seeds])=selector_rows(plan);
    let result=split_k::web_split_route_test(&v.nodes,&v.regions,&v.arms,&v.strs,&v.text,&plan.code,
        &routes,&derives,u32::try_from(region).unwrap(),router,each,seeds).unwrap();
    assert!(result>=0);
    (result>0).then(|| plan.str(plan.routes[result as usize-1].name))
// data_library share
    let count=u32::try_from(modules.len()).map_err(|_|"split module count")?;
    let mut f=Facts::default();
    for (route,module) in modules {
        match split_k::web_split_share_input(count,module.as_bytes()).map_err(|e|format!("{e:?}"))? {
            0=>return Ok(None),
            1=>{},
            -3=>return Err(format!("The {route} module does not open as an activation")),
            n=>return Err(format!("split module error {n}")),
        }
        let start=f.rows.len();
        f.append(&read(module)?)?;
        match split_k::web_split_scope(f.store.as_bytes(),&f.rows[start..]).map_err(|e|format!("{e:?}"))? {
            0=>return Ok(None),
            1=>{},
            n=>return Err(format!("split scope error {n}")),
        }
    }
    f.index(reserved)?;
    let mut marks=vec![0;f.names.len()*2];
    let mut ends=vec![0;modules.len()*2+1];
    let out=super::split_write(f.store.len(),|dst| split_k::web_regions_data_library(f.store.as_bytes(),&f.names,
        &f.modules,&f.statements,&f.declared,&f.uses,&f.symbols,&f.extra,&mut marks,dst,&mut ends))?;
    if out.is_empty() {return Ok(None)}
    let library=out[..ends[0] as usize].to_owned();
    let mut result=BTreeMap::new();
    let mut start=ends[0] as usize;
    for (i,&route) in modules.keys().enumerate() {
        let stop=ends[1+i*2] as usize;
        let module=&out[start..stop];
        if read(module)?.statements.len()!=ends[2+i*2] as usize {
            return Err(format!("The {route} module's statements merge without the library"));
        }
        result.insert(route,module.to_owned());
        start=stop;
    }
    read(&format!("export default function(){{{library}}}"))?;
    Ok(Some((library,result)))
// data_split shares
    #[cfg(test)]
    let forced=plan.facts.publication_work.count_data_documents as u8;
    #[cfg(not(test))]
    let forced=0;
    let fallback=plan.route_index().fallback();
    let matches=documents.iter().map(|(url,_)|
        plan.route_pattern(url).or(fallback).map_or(u32::MAX,|i|u32::try_from(i).unwrap())
    ).collect::<Vec<_>>();
    let mut store=vec![];
    let mut routes=vec![];
    for r in plan.routes.iter() {
        let pages=plan.str(r.pages);
        routes.extend([r.notfound as u32,(r.render==exact_plan::RenderPolicy::Build) as u32,
                       u32::try_from(store.len()).unwrap(),u32::try_from(pages.len()).unwrap()]);
        store.extend_from_slice(pages.as_bytes());
    }
    let mut rows=vec![0;3*matches.len()];
    let n=split_k::web_split_route_rows(&store,&routes,&matches,&mut rows).unwrap();
    rows.truncate(3*usize::try_from(n).unwrap());
    split_k::web_split_admitted(&rows,written as u8,1,forced).unwrap()==1
// data_split runtime
    super::split_write(2048+library.unwrap_or_default().len(),|dst|split_k::web_split_runtime(
        library.unwrap_or_default().as_bytes(),library.is_some() as u8,dst)).unwrap()
// data_split route_module
    #[cfg(test)]
    let seed=_census.publication_work.evaluate_in_data_module as u8;
    #[cfg(not(test))]
    let seed=0;
    super::split_write(activation.len()+64,|dst|split_k::web_split_module(activation.as_bytes(),seed,dst))
        .map_err(|e| if e=="split error -3" {"A data split activation is not one emitted script".into()} else {e})
// data_split boot
    let (store,rows)=super::split_pairs(routes.iter().copied());
    super::split_write(store.len()+1024,|dst|split_k::web_split_boot(runtime.as_bytes(),&store,&rows,dst)).unwrap()
// data_split chain
    let parents=plan.routes.iter().map(|r|r.parent.map_or(u32::MAX,|i|i.0)).collect::<Vec<_>>();
    let fallback=plan.routes.iter().map(|r|r.notfound as u8).collect::<Vec<_>>();
    let mut ids=vec![0;parents.len()];
    let n=split_k::web_split_chain(&parents,&fallback,u32::try_from(route).map_err(|_|"split route")?,&mut ids)
        .map_err(|e|format!("{e:?}"))?;
    let n=usize::try_from(n).map_err(|_|format!("split chain error {n}"))?;
    Ok(ids[..n].iter().map(|&i|plan.str(plan.routes[i as usize].name)).collect())
// data_split tab_panel_active_expr
    let (_,depth)=crate::route_scroll::entry_frame(plan,region_id).flatten()?;
    let row=plan.region(region_id);
    let parent=crate::route_scroll::dom_parent(plan,row.parent,row.arm)?;
    let panel=crate::output::is_tabpanel(plan,parent.0 as usize);
    let tab=scope.item(depth,joined)?;
    let text=super::split_write(256,|dst|split_k::web_split_tab(tab.as_bytes(),panel as u8,dst)).unwrap();
    (!text.is_empty()).then_some(text)
// data_arms split
    super::data_library::move_arms(library,modules,selectors)
// data_library inert
    let (store,rows)=initializer_rows(e,source,bound);
    match split_k::web_split_inert(store.as_bytes(),&rows).unwrap() {
        0=>false, 1=>true, status=>panic!("unexpected initializer status {status}")
    }
