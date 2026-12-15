    let cold=cold_entries as u32;
    let development=options.development;
    let fragment=options.fragment.is_some();
    let embed=census.embed.is_some();
    let snapshot_present=snapshot.is_some();
    let edit=census.edit_only;
    // Probe the policy with positive answers before invoking expensive
    // siblings. Eligibility for transactions reads the updated census.
    let decide=|selected,surface,literal,eligible,defer,sdui,tx,share,data,url,stack|
        publication::web_publication_regions(cold,development,fragment,embed,
            snapshot_present,selected,surface,routed,literal,eligible,defer,sdui,
            tx,edit,share,data,url,stack).unwrap();
    let launch=decide(false,false,true,true,true,true,false,true,true,true,true)&256!=0;
    let selected=launch && routes::split::selected(&plan);
    let surface=launch && !selected && drawing::Drawings::any_surface(&plan);
    let query=decide(selected,surface,true,true,true,true,false,true,true,true,true);
    let literal=query&1!=0 && regions::literal::admitted(&plan,&routes,census,&all_tabs);
    let eligible=query&2!=0 && regions::eligible(&plan);
    let defer=eligible && cold==0 && regions::can_defer(&plan);
    let sdui=query&8!=0 && sdui::publish::plan_uses_sdui(&plan);
    let policy=|tx,share,data,url,stack|decide(selected,surface,literal,eligible,defer,
        sdui,tx,share,data,url,stack);
    let initial=policy(false,false,false,false,false);
    let uses_sdui=initial&8!=0;
    let literal_regions=initial&1!=0;
    let request_regions=initial&2!=0;
    census.split_regions=initial&4!=0;
    let tx=region_tx::check_eligible(&plan,options,census,snapshot_present,
        literal_regions,request_regions);
    let gates=policy(tx,true,true,true,true);
    let tx_split=gates&16!=0;
    census.tx_split=tx_split;
    let release_single_session=tx_opt::release_single_session(&plan,options,census,tx_split);
    let share=gates&32!=0 && drawing::Drawings::can_share_data(&plan);
    let data=share && regions::data_split::admitted(&plan,&routes,map);
    let url=gates&64!=0 && regions::share_url(shells.len(),routes.len(),plan.routes.len());
    let stack=gates&128!=0 && !regions::stack_views(&plan).is_empty();
    let flags=policy(tx,share,data,url,stack);
    census.data_regions=flags&32!=0;
    census.shared_region_url=flags&64!=0;
