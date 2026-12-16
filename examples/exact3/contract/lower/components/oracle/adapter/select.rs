            let mut book=Occurrences::default();
            let mut sites=Vec::new();
            for &i in all {
                let (_,span,key)=contexts[i as usize];
                sites.extend([book.span(span),key,body[pair_ids[i as usize] as usize]]);
            }
            for (word,id) in sites.iter_mut().step_by(3).zip(book.resolve(false).0){*word=id;}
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
