        let mut names=Stream::new();
        let mut parents=Vec::new();
        let mut excluded=Vec::new();
        let index=|i:usize|u32::try_from(i).unwrap();
        let opaque=Expr::Ident(String::new(),routes.span);
        for row in &routes.rows {
            let value=row.guard.as_ref().map(|g|Expr::Str(g.redirect_to.clone(),g.span));
            names.push(&row.name,value.as_ref().unwrap_or(&opaque));
            parents.push(row.parent.map(index).unwrap_or(u32::MAX));
            excluded.push(row.notfound as u8);
        }
        let mut slots=Stream::new();
        let mut resources=Stream::new();
        let plan=self.b.plan();
        for &id in &self.slots { slots.push(plan.str(plan.slot(id).name),&opaque); }
        for r in &plan.resources { resources.push(plan.str(r.name),&opaque); }
        let defaults=crate::attribute_projection::policy_stream(&routes.fields);
        let mut result=vec![0;4+plan.resources.len()];
        let mut schedule=vec![0;2*parents.len()];
        for (i,row) in routes.rows.iter().enumerate() {
            let fields=crate::attribute_projection::policy_stream(&row.fields);
            let n=cl_ffi::cl_routes_guard_chain(&names.data,&parents,&excluded,index(i),&mut schedule).unwrap();
            assert_ne!(n,u32::MAX);
            let mut ledger=vec![0;1+3*(n as usize/2)];
            for pair in schedule[..n as usize].chunks_exact(2) {
                let guard=routes.rows[pair[0] as usize].guard.as_ref().unwrap();
                let code=self.expr_code(&guard.condition,scope,0)?;
                let (form,name)=match &guard.condition{
                    Expr::Ident(n,_)=>(1,n.as_str()),
                    Expr::Unary(contract_syntax::UnOp::Not,e,_)=>match &**e{
                        Expr::Ident(n,_)=>(2,n.as_str()),_=>(0,"")
                    },
                    _=>(0,"")
                };
                let mut requested=Stream::new();
                for name in contract_syntax::inline::routes::guard_root_resources(file,&guard.condition) {
                    requested.push(&name,&opaque);
                }
                let mut label=vec![0;1+name.len()];
                let used=cl_ffi::cl_routes_guard_row(pair[1],code.offset,code.len,form,name.as_bytes(),
                    &resources.data,&requested.data,&slots.data,&defaults.data,&fields.data,
                    &mut ledger,&mut result,&mut label).unwrap();
                assert_ne!(used,u32::MAX);
                if used==0 {continue}
                let at=3*ledger[0] as usize;
                let code=exact_plan::Code{offset:ledger[at-1],len:ledger[at]};
                let hold=(result[0]!=u32::MAX).then(||self.slots[result[0] as usize]);
                let pending=if result[1]==u32::MAX {""} else {
                    let (stream,source)=if result[2]==1 {(&fields,&row.fields)}else{(&defaults,&routes.fields)};
                    let ord=stream.offsets.binary_search(&result[1]).unwrap();
                    let Expr::Ident(s,_)=&source[ord].value else {unreachable!()};
                    s.as_str()
                };
                self.b.route_guard_full(exact_plan::RoutesId(index(i)),code,exact_plan::RoutesId(ledger[at-2]),
                    std::str::from_utf8(&label[..result[3] as usize]).unwrap(),&result[4..used as usize],pending,hold);
            }
        }
        Ok(())
    }
