        let select=|ready,nodes:&[u8]| port::native::ffi::cp_session_regboot_shape(
            SELECT,links.property_mask,links.regions.is_some(),ready,nodes).unwrap();
        let mut shape=select(false,&[]);
        if shape==16 {
            let nodes=p.nodes.iter().map(|n|n.node_type).collect::<Vec<_>>();
            shape=select(true,&nodes);
        }
        if shape==u32::MAX {return Err("link the declared region".into());}
        let mut link=links.regions.unwrap();
        let columns=links.selected_columns::<SELECT>();
        let template=match shape&3 {
            0=>None,
            1=>{
                link.shape=crate::regions::check::<false, SELECT>;
                Some(crate::regions::shape::<false, SELECT> as crate::regions::RegionTemplate)
            }
            2=>{
                link.shape=crate::regions::check::<true, SELECT>;
                Some(crate::regions::shape::<true, SELECT> as crate::regions::RegionTemplate)
            }
            _=>unreachable!(),
        };
        let program=(link.lower)(p,lower,links.styles,columns,template)?;
        let (mut link,program)=if shape&4!=0 {
            crate::lists::cells::select(p,links.style_column.unwrap(),link,program)
        }else{(link,program)};
        let window_link=if shape&8!=0 {
            crate::tabs::window_link(crate::lists::cells::authored(program.as_ref()))
        }else{None};
        let contextual=crate::theme::contextual(links);
        let windowed=windowed_parent::<SELECT>(p,parent);
        let choose=|ready,eager| port::native::ffi::cp_session_regboot_step(
            shape,windowed,contextual,ready,eager,window_link.is_some()).unwrap();
        let mut requests=choose(false,false);
        if requests==8 {requests=choose(true,crate::lists::fallback_eager(p,parent));}
        assert!(requests<8);
        if requests&1!=0 {link=list::select(p,parent,link);}
        links.regions=Some(link);
        let mut image=Image::<DATA>::new(&state,&changes);
        image.questions=Some(&questions);
        let keyed=link.kept.and_then(|k|Some((k,(k.rows)(program.as_ref())?)));
        let regions:BTreeSet<_>=if requests&4!=0 {
            crate::lists::window_regions(p,contextual).map(|(i,_)|i).collect()
        }else{BTreeSet::new()};
        let policy=port::native::ffi::cp_session_regboot_rows(
            requests,link.kept.is_some(),keyed.is_some(),!regions.is_empty()).unwrap();
        assert!(policy<8);
        let keyed=if policy&1!=0 {keyed}else{None};
        let windows=(policy&2!=0).then(||Windows::new(regions,state.graph.clock_source()+1,window_link));
        let positions=policy&4!=0 && (link.kept.unwrap().fns.reads_index)(p);
