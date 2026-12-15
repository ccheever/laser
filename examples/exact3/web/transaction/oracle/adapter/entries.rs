// tx_patch wire_cold_patch
    let mut size=dom.len()+4096;
    loop {
        let (mut dst,mut key,mut tmp)=(vec![0;size],vec![0;size],vec![0;size]);
        let n=transaction_k::web_transaction_wire_cold_patch(dom.as_bytes(),has_head,routed_rows,
            mount.as_bytes(),placement.as_bytes(),remove.as_bytes(),after_patch.as_bytes(),
            &mut dst,&mut key,&mut tmp).unwrap();
        match n {
            -1 => size*=2,
            x if x<0 => {
                return Err(write_tx(size,|out|transaction_k::web_transaction_patch_error(
                    x,&key,mount.as_bytes(),placement.as_bytes(),&mut tmp,out)).unwrap());
            }
            _ => {dst.truncate(n as usize); return Ok(String::from_utf8(dst).unwrap());}
        }
    }
// tx_opt no_resources
    transaction_k::web_transaction_no_resources(development,plan.facts.tx_split,
        plan.facts.release_single_session,!plan.resources.is_empty()).unwrap()
// tx_opt newest_only_no_resources
    transaction_k::web_transaction_newest_only_no_resources(development,plan.facts.tx_split,
        plan.facts.release_single_session,!plan.resources.is_empty(),&tx_modes(plan)).unwrap()
// tx_opt release_single_session
    transaction_k::web_transaction_release_single_session(options.development,options.fragment.is_some(),
        census.embed.is_some(),census.edit_only,census.split_regions,crate::routes::visit_state(plan),
        crate::resource::sources::platforms(plan),crate::window_mode::enabled(plan),tx_split,
        plan.nodes.len() as u32).unwrap()
// tx_opt no_delivery_routed
    transaction_k::web_transaction_no_delivery_routed(development,cold,!plan.fetches.is_empty(),
        !plan.resources.is_empty(),!plan.mutations.is_empty(),!plan.timers.is_empty(),
        crate::commands::enabled(plan),plan.facts.drawings.enabled(),
        crate::resource::sources::platforms(plan),crate::window_mode::enabled(plan)).unwrap()
// tx_opt cold_patch_eligible
    transaction_k::web_transaction_cold_patch_eligible(plan.facts.tx_split,development,restore_readers,
        split_regions,crate::routes::visit_state(plan),crate::resource::sources::platforms(plan),focus,
        crate::projection::nodes::scoped_ids(plan),retire,list_windows,has_virtualized_list(plan),
        mode_children,split,drawing,plan.facts.worlds.enabled(),plan.facts.modules.enabled(),
        plan.facts.motion.enabled(),plan.facts.media.enabled(),mode_sheet,count_platform,viewport_lists,
        crate::web_persist::has_persisted_slots(plan),crate::leaf_updates::enabled(plan),plan.nodes.len() as u32).unwrap()
// tx_opt defer_nav_eligible
    transaction_k::web_transaction_defer_nav_eligible(plan.facts.tx_split,development,startup,visit,
        is_embed,split,!plan.resources.is_empty(),!plan.route_guards.is_empty(),!plan.redirects.is_empty(),
        !plan.query_params.is_empty(),needs_boot_url_parse(plan),
        crate::routes::codec::CodecSpec::from_plan(plan).has_typed_params(),
        plan.routes.iter().any(|r|plan.str(r.pattern).contains(':') &&
            (r.parent.is_some()||plan.route_static_pages(r).is_none()))).unwrap()
// tx_opt prune_dead_mutation_runtime
    let modes=tx_modes(plan);
    crate::tx_patch::write_tx(runtime.len(), |dst| transaction_k::web_tx_opt(runtime.as_bytes(),
        development, delivery, drop_adopt, plan.facts.tx_split, plan.facts.release_single_session,
        !plan.resources.is_empty(),crate::routes::visit_state(plan),plan.nodes.len() as u32,&modes,dst)).unwrap()
// tx_opt extract_scope_key
    match transaction_k::web_transaction_span(4,full_session.as_bytes()).unwrap(){
        4=>Err("defer_nav: missing scopeKey".into()),
        5=>Err("defer_nav: unterminated scopeKey".into()),
        x=>Ok(&full_session[(x>>32) as usize..x as u32 as usize])
    }
// region_tx extract_tx_script
    match transaction_k::web_transaction_span(0,html.as_bytes()).unwrap(){
        1=>Err("Missing tx boot marker in cold document".into()),
        2=>Err("Missing inline script opener before tx boot marker".into()),
        3=>Err("Missing inline script closer after tx boot marker".into()),
        x=>Ok(&html[(x>>32) as usize..x as u32 as usize])
    }
// tx_wake maybe_defer_boot
    let (store,pairs)=crate::tx_patch::pairs_tx(integrity);
    let mut size=patched.len()+store.len()+4096;
    loop {
        let (mut html,mut boot)=(vec![0;size],vec![0;size]);
        let (mut path,mut sri,mut sizes)=([0;54],[0;51],[0]);
        let n=transaction_k::web_transaction_maybe_defer_boot(patched.as_bytes(),defer_nav,
            doc.has_inline_tabs,doc.has_reactive_each,doc.has_cold_handlers,!plan.timers.is_empty(),
            !plan.resources.is_empty(),!plan.module_events.is_empty(),!plan.tools.is_empty(),
            !plan.sequences.is_empty(),plan.facts.drawings.enabled(),plan.facts.media.enabled(),
            plan.facts.modules.enabled(),crate::window_mode::enabled(plan),&store,&pairs,&mut html,
            &mut boot,&mut path,&mut sri,&mut sizes).unwrap();
        if n==0{return Ok(None)}
        if n==-1{size*=2;continue}
        assert!(n>0);
        html.truncate(n as usize);
        boot.truncate(sizes[0] as usize);
        let boot_path=String::from_utf8(path.to_vec()).unwrap();
        let url=crate::tx_patch::write_tx(55,|dst|transaction_k::web_transaction_boot_url(&path,dst)).unwrap();
        files.insert(boot_path.clone(),boot);
        return Ok(Some(DeferredBoot{html:String::from_utf8(html).unwrap(),
            integrity:BTreeMap::from([(url,String::from_utf8(sri.to_vec()).unwrap())]),boot_path}))
    }
// tx_lazy eligible_plan
    transaction_k::web_transaction_lazy_eligible(options.development,options.fragment.is_some(),
        census.embed.is_some(),census.edit_only,census.split_regions,crate::routes::visit_state(plan),
        !all_timers_cold_off(plan),!plan.module_events.is_empty(),!plan.tools.is_empty(),
        !plan.sequences.is_empty(),plan.facts.drawings.enabled(),plan.facts.media.enabled(),
        plan.facts.modules.enabled(),crate::window_mode::enabled(plan),crate::web_persist::has_persisted_slots(plan),
        crate::tx_opt::has_virtualized_list(plan),crate::resource::sources::platforms(plan)).unwrap()
// tx_lazy maybe_wrap_documents
    if !eligible_plan(plan,options,census){return}
    let mut names=Vec::new();
    let mut hashes=Vec::new();
    let mut info=Vec::new();
    for file in document_files {
        let Some(html)=files.get(file) else {continue};
        if let Some((hash,words))=analyze_k(plan,html){
            names.push(file);
            hashes.extend(hash);
            info.extend(words);
        }
    }
    if names.is_empty(){return}
    let kept=if crate::web_keep::eligible_indices(plan,census).is_empty(){String::new()}
        else {format!("exact:kept:v1:{}:",crate::web_keep::plan_digest12(plan))};
    let mut leaders=vec![0;names.len()];
    let mut external=vec![0;names.len()];
    let count=transaction_k::web_transaction_maybe_wrap_documents(&hashes,&info,&mut leaders,&mut external).unwrap();
    assert_eq!(count,names.len() as i64);
    let mut payloads=Vec::new();
    let mut pending=Vec::new();
    for (i,name) in names.iter().enumerate(){
        let html=&files[*name];
        let row=&info[i*3..][..3];
        let lead=leaders[i] as usize;
        let owner=i==lead;
        payloads.push(if owner{payload_k(plan,html,row,&kept,external[i]!=0,true)}else{None});
        if let Some((data,path,sri))=&payloads[lead]{
            pending.push(((*name).clone(),wrap_k(html,row,data,path,sri,true).into_bytes()));
            if owner && !path.is_empty(){pending.push((path.clone(),data.clone()))}
        }
    }
    for (file,bytes) in pending {files.insert(file,bytes);}
// tx_lazy wrap_document
    let (_,row)=analyze_k(plan,html.as_bytes())?;
    let (data,path,sri)=payload_k(plan,html.as_bytes(),&row,"",row[2]!=0,false)?;
    let output=wrap_k(html.as_bytes(),&row,&data,&path,&sri,false);
    Some((output,(!path.is_empty()).then_some((path,data))))
// activation_cache eligible
        transaction_k::web_activation_cache_eligible(census.development,census.paint.is_some(),
            census.edit_scripts.is_some(),!census.sites.is_empty(),census.embed.is_some(),
            census.fragment.is_some(),plan.facts.cold_region.is_some()).unwrap()
// tx_lazy all_timers_cold_off
    plan.timers.iter().all(|timer| {
        let action=crate::tx_opt::tx_ops(plan,plan.action(timer.action).body);
        let Some(gate)=crate::tx_opt::tx_body(plan,timer.gate) else {return false};
        let index=transaction_k::web_transaction_timer_slot(&action,&gate,plan.slots.len() as u32).unwrap();
        if index<0{return false}
        let Some(init)=crate::tx_opt::tx_body(plan,plan.slots[index as usize].init) else {return false};
        transaction_k::web_transaction_timer_cold_off(&init).unwrap()
    })
// tx_opt expr_pure_static
    let router=plan.router.map(|r|r.0);
    match transaction_k::web_transaction_expr_pure_static(&tx_ops(plan,code),false,allow_local_item,
        plan.facts.route_arms.is_some(),router.is_some(),router.unwrap_or_default()).unwrap(){
        1=>true,
        2=>only_reads_route_name(plan,code,router.unwrap() as u64),
        _=>false,
    }
// tx_opt only_reads_route_name
    let mut words=Vec::new();
    let mut ends=Vec::new();
    for body in std::iter::once(code).chain(plan.derives.iter().map(|d|d.body)){
        let Some(part)=tx_body(plan,body) else{return false};
        words.extend(part);
        ends.push(u32::try_from(words.len()).unwrap());
    }
    transaction_k::web_transaction_route_name(&words,&ends,router).unwrap()==1
// tx_opt route_mutations
    let mut queue=crate::regions::codes(plan);
    queue.extend(plan.timers.iter().map(|t|plan.action(t.action).body));
    let mut intern=std::collections::BTreeMap::new();
    let mut text=|id|{let slot=intern.len() as u32; *intern.entry(plan.str(id)).or_insert(slot)};
    let names=plan.fetches.iter().map(|f|text(plan.sources[f.source.0 as usize].name)).collect::<Vec<_>>();
    let mut mutations=vec![0;plan.mutations.len()];
    let mut pairs=vec![0;mutations.len()];
    let mut pending=vec![0;mutations.len()];
    let mut fetches=vec![0;names.len()];
    while !queue.is_empty(){
        let sends=crate::active::walk(plan,std::mem::take(&mut queue)).into_iter()
            .filter(|i|i.op==exact_plan::Opcode::Send)
            .flat_map(|i|[i.args[0] as u32,text(exact_plan::StrId(i.args[1] as u32))]).collect::<Vec<_>>();
        let count=transaction_k::web_transaction_route_mutations(&sends,&names,&mut mutations,&mut fetches,&mut pairs,&mut pending).unwrap();
        for &id in &pending[..usize::try_from(count).unwrap()]{
            if let Some(action)=plan.mutations[id as usize].then {queue.push(plan.action(action).body)}
        }
    }
    (mutations.iter().enumerate().filter_map(|(i,&v)|(v!=0).then_some(i)).collect(),
     fetches.iter().enumerate().filter_map(|(i,&v)|(v!=0).then_some(i)).collect(),
     pairs.iter().enumerate().filter_map(|(i,&v)|v.checked_sub(1).map(|j|(i,j as usize))).collect())
// tx_opt cold_nav_core
    let mut roots=Vec::new();
    let mut ends=Vec::new();
    for row in &plan.routes {
        if !row.notfound && row.parent.is_none(){
            roots.extend(crate::resource::quote(plan.str(row.name)).as_bytes());
            ends.push(u32::try_from(roots.len()).unwrap());
        }
    }
    let dynamic=plan.routes.iter().any(|r|plan.str(r.pattern).contains(':'));
    crate::tx_patch::write_tx(full_session.len(),|dst|transaction_k::web_transaction_cold_nav_core(
        full_session.as_bytes(),&roots,&ends,crate::routes::expanded(plan),dynamic,dst))
        .map_err(|e|if e==-4{"defer_nav: missing scopeKey".into()}else{"defer_nav: unterminated scopeKey".into()})
// tx_opt cold_nav_intercept
    let authored=plan.handlers.iter().any(|h|h.event==exact_plan::EventKind::Navigate);
    Ok(crate::tx_patch::write_tx(0,|dst|transaction_k::web_transaction_cold_nav_intercept(authored,dst)).unwrap())
// tx_opt build_nav_module
    let prelude=crate::routes::prelude(plan,true,false);
    let full=crate::routes::session(plan,no_delivery_routed(plan,false,false),false,false,(false,false))?;
    let href=crate::routes::href_helper(plan);
    let generated=crate::tx_patch::write_tx(full.len(),|dst|{
        let mut tmp=vec![0;dst.len()];
        transaction_k::web_transaction_build_nav_module(full.as_bytes(),prelude.as_bytes(),
            href.as_deref().unwrap_or("").as_bytes(),dst,&mut tmp)
    }).map_err(|e|{
        if e>=-11{
            let part=["scopeKey","routeMove","let nav","writeRecord","routeAddress","stamp","boot try","routeFocus"];
            return format!("nav_module: missing {}",part[(-4-e) as usize])
        }
        let anchor=["function routeCommit(){","navigation.addEventListener('currententrychange',(","});addEventListener('pageshow'"][(-12-e) as usize];
        format!("event attachment needs exactly one {anchor:?} hook; restore the DOM attachment seam")
    })?;
    href?;
    Ok(generated)
