            let mut raw_sites=Vec::new();
            for &i in all{
                let pair=pair_ids[i as usize];
                raw_sites.extend([pair,contexts[i as usize].2,body[pair as usize]]);
            }
            let mut sites=vec![0;raw_sites.len()];
            assert_eq!(cl_ffi::ffi::cl_components_places(0,id as u32,&raw_sites,&mut vec![0;4*all.len()],&mut sites).unwrap(),0);
            let flags=u32::from(allow_frames)+2*u32::from(expanded.unexpanded.contains(name))+4*u32::from(has_a11y_tmpl);
            let mut result=vec![0;all.len()+1];
            assert_eq!(cl_ffi::ffi::cl_components_select(&sites,flags,&mut result).unwrap(),0);
            if result[0]!=0 {next_keep.insert(name.clone());}
            for (&i,&key) in all.iter().zip(&result[1..]) {
                if key==u32::MAX {continue;}
                let sp=contexts[i as usize].1;
                let ctx=ContextKey{popover_child:key&2!=0,a11y_merged:key&1!=0};
                defs.insert((name.clone(),ctx),());
                next_sites.insert((name.clone(),sp));
                site_contexts.insert((name.clone(),sp),ctx);
            }
