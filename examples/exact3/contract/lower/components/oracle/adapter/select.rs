            let mut ids=BTreeMap::new();
            let mut sites=Vec::new();
            for (span,ctx) in all {
                let next=ids.len() as u32;
                let key=ctx.map_or(u32::MAX, |k| 2*u32::from(k.popover_child)+u32::from(k.a11y_merged));
                sites.extend([*ids.entry(span).or_insert(next),key,u32::from(body_sites.contains(&(name.as_str(),*span)))]);
            }
            let flags=u32::from(allow_frames)+2*u32::from(expanded.unexpanded.contains(name))+4*u32::from(has_a11y_tmpl);
            let mut result=vec![0;all.len()+1];
            assert_eq!(cl_ffi::ffi::cl_components_select(&sites,flags,&mut result).unwrap(),0);
            if result[0]!=0 {next_keep.insert(name.clone());}
            for ((sp,_),&key) in all.iter().zip(&result[1..]) {
                if key==u32::MAX {continue;}
                let ctx=ContextKey{popover_child:key&2!=0,a11y_merged:key&1!=0};
                defs.insert((name.clone(),ctx),());
                next_sites.insert((name.clone(),*sp));
                site_contexts.insert((name.clone(),*sp),ctx);
            }
