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
    let mut keys=Vec::new();
    let mut bounds=Vec::new();
    for name in document_files.iter().chain(files.keys()){
        keys.extend_from_slice(name.as_bytes());
        bounds.push(u32::try_from(keys.len()).unwrap());
    }
    let mut ids=vec![0;document_files.len()];
    let length=transaction_k::web_transaction_documents(&keys,&bounds,
        document_files.len().try_into().unwrap(),&mut ids).unwrap();
    ids.truncate(length.try_into().unwrap());
    let entries=files.iter().collect::<Vec<_>>();
    let mut names=Vec::new();
    let mut input=Vec::new();
    let mut ends=Vec::new();
    for id in ids{
        let (file,bytes)=entries[id as usize];
        names.push(file.clone());
        input.extend_from_slice(bytes);
        ends.push(u32::try_from(input.len()).unwrap());
    }
    let keep=TxKeepInput::keep(plan,census);
    let encoded=match transaction_k::web_transaction_keep_requested(&keep.m,&keep.data).unwrap(){
        0=>Vec::new(),1=>plan.encode(),other=>panic!("keep indices {other}")
    };
    let mut rows=vec![0;4*names.len()];
    let mut info=vec![0;3*names.len()];
    let mut leaders=vec![0;names.len()];
    let mut size=input.len()+4096;
    loop{
        let (mut dst,mut tmp)=(vec![0;size],vec![0;size]);
        let count=transaction_k::web_transaction_lazy_batch(&input,&ends,!plan.resources.is_empty(),
            plan.router.is_some(),&encoded,&mut info,&mut leaders,&mut rows,&mut dst,&mut tmp).unwrap();
        if count==-1{size=size.checked_mul(2).unwrap();continue}
        for row in rows.chunks_exact(4).take(usize::try_from(count).unwrap()){
            let a=row[1] as usize;
            let b=a+row[2] as usize;
            files.insert(names[row[0] as usize].clone(),dst[a..b].to_vec());
            if row[3]!=0{
                let path=String::from_utf8(dst[b..b+54].to_vec()).unwrap();
                files.insert(path,dst[b+54..b+54+row[3] as usize].to_vec());
            }
        }
        return
    }
// tx_lazy wrap_document
    let mut size=html.len()+4096;
    loop {
        let (mut dst,mut tmp,mut path,mut sizes)=(vec![0;size],vec![0;size],vec![0;54],[0;2]);
        match transaction_k::web_transaction_single(html.as_bytes(),!plan.resources.is_empty(),
            plan.router.is_some(),&mut dst,&mut tmp,&mut path,&mut sizes).unwrap(){
            -1=>{size=size.checked_mul(2).unwrap();continue},
            0=>return None,
            1=>{
                dst.truncate(sizes[0] as usize);
                tmp.truncate(sizes[1] as usize);
                return Some((String::from_utf8(dst).unwrap(),
                    (sizes[1]!=0).then(||(String::from_utf8(path).unwrap(),tmp))))
            },
            code=>panic!("single {code}")
        }
    }
// activation_cache eligible
        transaction_k::web_activation_cache_eligible(census.development,census.paint.is_some(),
            census.edit_scripts.is_some(),!census.sites.is_empty(),census.embed.is_some(),
            census.fragment.is_some(),plan.facts.cold_region.is_some()).unwrap()
// tx_lazy all_timers_cold_off
    let view=crate::tx_opt::TxBodies::new(plan);
    let timers=plan.timers.iter().flat_map(|timer|{
        let action=plan.action(timer.action).body;
        [action.offset,action.len,timer.gate.offset,timer.gate.len]
    }).collect::<Vec<_>>();
    let slots=plan.slots.iter().flat_map(|s|[s.init.offset,s.init.len]).collect::<Vec<_>>();
    transaction_k::web_transaction_timers_off(&plan.code,&timers,&slots,&view.derives,&view.inputs,&view.ends).unwrap()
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
    let view=TxBodies::new(plan);
    let roots=crate::regions::codes(plan).into_iter().chain(plan.timers.iter().map(|t|plan.action(t.action).body))
        .flat_map(|c|[c.offset,c.len]).collect::<Vec<_>>();
    let actions=plan.mutations.iter().flat_map(|m|m.then.map_or([0,0],|id|{
        let c=plan.action(id).body; [c.offset,c.len]
    })).collect::<Vec<_>>();
    let names=plan.fetches.iter().map(|f|plan.sources[f.source.0 as usize].name.0).collect::<Vec<_>>();
    let mut bounds=vec![0];
    let mut text=Vec::new();
    for s in &plan.strings{
        text.extend_from_slice(s.as_bytes());
        bounds.push(text.len().try_into().unwrap());
    }
    let mut mutations=vec![0;plan.mutations.len()];
    let mut pairs=vec![0;mutations.len()];
    let mut fetches=vec![0;names.len()];
    assert_eq!(0,transaction_k::web_transaction_mutation_closure(&plan.code,&text,&view.derives,
        &view.inputs,&view.ends,&roots,&actions,&bounds,&names,&mut mutations,&mut fetches,&mut pairs).unwrap());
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
// tx_opt mutation_row
    let compact=newest_only_no_resources(plan,development);
    let mode=match row.mode{
        exact_plan::MutationMode::Newest=>0,exact_plan::MutationMode::Queue=>1,_=>2
    };
    let refs=plan.mutation_refreshes[row.refreshes.start as usize..(row.refreshes.start+row.refreshes.len) as usize]
        .iter().map(|r|r.resource.0).collect::<Vec<_>>();
    crate::tx_patch::write_tx(then_fn.len()+dec.len(),|dst|transaction_k::web_transaction_mutation_row(
        slot.try_into().unwrap(),mode,compact,false,&refs,then_fn.as_bytes(),dec.as_bytes(),dst)).unwrap()
// tx_opt emit_cold_boot
    js.push_str(&crate::tx_patch::write_tx(256,|dst|transaction_k::web_transaction_emit_cold_boot(keep_hydration,dst)).unwrap());
    controls.finish_adoption(js,presses,"verdict!=='Accepted'");
// tx_opt hoist_mutations_eligible
    transaction_k::web_transaction_hoist_mutations_eligible(plan.facts.tx_split,newest_only_no_resources(plan,development),
        plan.facts.route_arms.is_some(),plan.mutations.len() as u32).unwrap()
// region_tx worth_splitting
    let nodes=plan.nodes.iter().flat_map(|n|[
        n.parent.map_or(0,|p|p.0+1),n.arm.map_or(0,|a|a.0+1),
        n.bindings.start,n.bindings.len,n.handlers.len]).collect::<Vec<_>>();
    let regions=plan.regions.iter().flat_map(|r|[
        r.parent.map_or(0,|p|p.0+1),r.arm.map_or(0,|a|a.0+1),
        r.arms.start,r.arms.len,r.subject.offset,r.subject.len,r.key.offset,r.key.len]).collect::<Vec<_>>();
    let bindings=plan.bindings.iter().flat_map(|b|[b.expr.offset,b.expr.len]).collect::<Vec<_>>();
    let strings=plan.strings.iter().map(|s|u32::try_from(s.len()).unwrap()).collect::<Vec<_>>();
    let view=crate::tx_opt::TxBodies::new(plan);
    let result=transaction_k::web_transaction_guarded_split(&crate::regions::route_guard_regions(plan),
        plan.arms.len().try_into().unwrap(),&nodes,&regions,&bindings,&plan.code,
        &view.derives,&view.inputs,&view.ends,&strings).unwrap();
    assert!(result>=0);
    result==1
// tx_opt literal_url_map_json
    let mut text=Vec::new();
    let mut rows=Vec::new();
    let mut push=|url:&str,name:&str,count:usize|{
        for s in [url,name]{
            rows.extend([u32::try_from(text.len()).unwrap(),u32::try_from(s.len()).unwrap()]);
            text.extend_from_slice(s.as_bytes());
        }
        rows.push(count.try_into().unwrap());
    };
    for row in &plan.routes{
        let pat=plan.str(row.pattern);
        let name=plan.str(row.name);
        match transaction_k::web_transaction_url_kind(pat.as_bytes(),row.notfound).unwrap(){
            0=>(),
            1=>push(pat,name,1),
            2=>if let Ok(docs)=crate::static_pages::expand_route_documents(plan,row){
                for (url,_) in &docs{push(url,name,docs.len());}
            },
            _=>unreachable!()
        }
    }
    crate::tx_patch::write_tx(text.len(),|dst|{
        transaction_k::web_transaction_url_map(&text,&rows,&mut vec![0;dst.len()],dst)
    }).unwrap()
// region_tx js_value
    let mut words=Vec::new();
    let mut text=Vec::new();
    tx_marshal(v,&mut words,&mut text);
    let bytes=crate::tx_patch::write_tx(text.len(),|dst|{
        transaction_k::web_transaction_literal(&words,&text,&mut vec![0;dst.len()],dst)
    }).unwrap();
    (!bytes.is_empty()).then_some(bytes)
// region_tx eligible
    let flags=[plan.facts.replies.enabled(),development,fragment,embed,snapshot,edit_only,
        literal_regions,request_regions].map(u8::from);
    if !transaction_k::web_transaction_region_gate(&flags,plan.router.is_some(),
        plan.routes.len().try_into().unwrap()).unwrap(){return false}
    let owners=plan.slots.iter().map(|s|u8::from(s.owner.is_some())).collect::<Vec<_>>();
    let mut text=Vec::new();
    let ends=plan.strings.iter().map(|s|{
        text.extend_from_slice(s.as_bytes());
        u32::try_from(text.len()).unwrap()
    }).collect::<Vec<_>>();
    let flags=[routes::split::selected(plan),routes::visit_state(plan),plan.facts.drawings.enabled(),
        crate::window_mode::enabled(plan),!plan.route_guards.is_empty(),!plan.redirects.is_empty(),
        regions::guarded_frames_pub(plan),routes::stateful(plan),routes::input(plan),
        regions::has_multi_route_guards(plan)].map(u8::from);
    if !transaction_k::web_transaction_region_plan(&flags,&owners,&text,&ends).unwrap(){return false}
    if !worth_splitting(plan){return false}
    let mut sources=Vec::new();
    for h in &plan.handlers{
        let kind=match h.event{
            EventKind::Navigate=>if regions::forwards_link(plan,h){1}else{2},
            _=>0
        };
        sources.extend([h.action.0,kind]);
    }
    let ids=plan.timers.iter().map(|t|t.action)
        .chain(plan.mutations.iter().filter_map(|m|m.then))
        .chain(plan.module_events.iter().map(|e|e.action))
        .chain(plan.tools.iter().map(|t|t.action))
        .chain(plan.sequences.iter().filter_map(|s|s.ended));
    for id in ids{sources.extend([id.0,0]);}
    let mut writes=Vec::new();
    let actions=plan.actions.iter().flat_map(|a|{
        writes.extend(a.writes.iter().map(|w|plan.write(w).slot.0));
        [a.body.offset,a.body.len,u32::try_from(writes.len()).unwrap()]
    }).collect::<Vec<_>>();
    let view=crate::tx_opt::TxBodies::new(plan);
    transaction_k::web_transaction_region_actions(&plan.code,&view.derives,&view.inputs,&view.ends,
        &sources,&actions,&writes,plan.router.unwrap().0).unwrap()
// region_tx constant_derives
    let view=crate::tx_opt::TxBodies::new(plan);
    let flags=plan.derives.iter().map(|d|u8::from(d.owner.is_some()) |
        (u8::from(d.unsettled)<<1) | (u8::from(crate::derive::validation_candidate(plan,d.body))<<2))
        .collect::<Vec<_>>();
    let mut keep=vec![0;flags.len()];
    assert_eq!(transaction_k::web_transaction_constant_candidates(&plan.code,&view.derives,
        &view.inputs,&view.ends,&flags,&mut keep).unwrap(),0);
    let mut literals=vec![None;keep.len()];
    let mut lengths=vec![0;keep.len()];
    for (i,&needed) in keep.iter().enumerate(){
        if needed!=0{
            literals[i]=runner.derive(plan.str(plan.derives[i].name)).as_ref().and_then(js_value);
            lengths[i]=literals[i].as_ref().map_or(0,|v|v.len().try_into().unwrap());
        }
    }
    assert_eq!(transaction_k::web_transaction_folded(&plan.code,&view.derives,
        &view.inputs,&view.ends,&lengths,&mut keep).unwrap(),0);
    let mut folded=literals.into_iter().enumerate().filter_map(|(i,s)|{
        if keep[i]==0{None}else{Some((i as u32,s.unwrap()))}
    }).collect();
    crate::tx_opt::prune_constant_record_fields(plan,runner,&mut folded,js_value);
    crate::plan::ConstantDerives::new(folded)
// tx_opt prune_constant_record_fields
    if !transaction_k::web_transaction_prune_enabled(plan.facts.tx_split,
        plan.facts.route_arms.is_some(),!folded.is_empty()).unwrap(){return}
    let view=TxBodies::new(plan);
    let mut roots=crate::regions::codes(plan);
    roots.extend(plan.slots.iter().map(|s|s.init));
    roots.extend(plan.mutations.iter().filter_map(|m|m.then).map(|id|plan.action(id).body));
    for r in &plan.resources{roots.extend(crate::active::resource_inputs(plan,r));}
    for t in &plan.timers{roots.extend([t.gate,t.key,plan.action(t.action).body]);}
    for d in &plan.derives{
        if d.owner.is_none() && crate::derive::validation_candidate(plan,d.body){roots.push(d.body)}
    }
    let roots=roots.into_iter().flat_map(|c|[c.offset,c.len]).collect::<Vec<_>>();
    let (mut words,mut text,mut ends,mut records)=(Vec::new(),Vec::new(),Vec::new(),Vec::new());
    for (i,derive) in plan.derives.iter().enumerate(){
        let previous=folded.get(&(i as u32));
        if previous.is_some(){
            if let Some(exact_plan::Value::Record(fields))=runner.derive(plan.str(derive.name)){
                for v in fields.iter(){
                    crate::region_tx::tx_marshal(v,&mut words,&mut text);
                    ends.extend([u32::try_from(words.len()).unwrap(),u32::try_from(text.len()).unwrap()]);
                }
            }
        }
        records.extend([previous.map_or(0,|s|u32::try_from(s.len()).unwrap()),
            u32::try_from(ends.len()/2).unwrap()]);
    }
    let mut sizes=vec![0;plan.derives.len()];
    let mut cap=4096+text.len();
    loop{
        let mut dst=vec![0;cap];
        let n=transaction_k::web_transaction_prune(&plan.code,&roots,&view.derives,&records,
            &words,&text,&ends,&mut sizes,&mut vec![0;cap],&mut dst).unwrap();
        if n == -1 {cap=cap.checked_mul(2).unwrap();continue}
        if n==0{return}
        let mut cursor=0usize;
        for (i,len) in sizes.into_iter().enumerate(){
            if len!=0{
                let end=cursor+len as usize;
                folded.insert(i as u32,String::from_utf8(dst[cursor..end].to_vec()).unwrap());
                cursor=end;
            }
        }
        assert_eq!(cursor,usize::try_from(n).unwrap());
        return
    }
