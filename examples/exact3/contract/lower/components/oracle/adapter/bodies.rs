            let order:Vec<_>=def.derives.iter().map(|&i|i as u32).collect();
            let mut jobs=vec![0;2*(order.len()*2+c.states.len()+c.actions.len()+1)];
            let key=u32::from(def.context.a11y_merged)+2*u32::from(def.context.popover_child);
            assert_eq!(cl_ffi::ffi::cl_components_bodies(&order,c.states.len() as u32,c.actions.len() as u32,
                key,crate::a11y_merge::needs_pass(&c.view),&mut jobs).unwrap(),0);
            let mut pending=jobs.chunks_exact(2).peekable();
            while matches!(pending.peek(),Some(j) if j[0]==1){
                let di=pending.next().unwrap()[1] as usize;
