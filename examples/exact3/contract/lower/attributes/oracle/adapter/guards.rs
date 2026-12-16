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
        let mut ledger=vec![0;1+3*parents.len()];
        let mut state=[0;10];
        let mut phase=0;
        let mut label=Vec::new();
        let mut fields=Stream::new();
        loop {
            let (row,cursor)=(state[1],state[2]);
            let mut requested=Stream::new();
            let mut code=exact_plan::Code::default();
            let mut form=0;
            let mut name="";
            match phase {
                0=>{},
                1=>{
                    let guard=routes.rows[state[8] as usize].guard.as_ref().unwrap();
                    code=self.expr_code(&guard.condition,scope,0)?;
                }
                2=>{
                    let guard=routes.rows[state[8] as usize].guard.as_ref().unwrap();
                    (form,name)=match &guard.condition{
                        Expr::Ident(n,_)=>(1,n.as_str()),
                        Expr::Unary(contract_syntax::UnOp::Not,e,_)=>match &**e{
                            Expr::Ident(n,_)=>(2,n.as_str()),_=>(0,"")
                        },
                        _=>(0,"")
                    };
                    for name in contract_syntax::inline::routes::guard_root_resources(file,&guard.condition) {
                        requested.push(&name,&opaque);
                    }
                    label.resize(1+name.len(),0);
                    fields=crate::attribute_projection::policy_stream(&routes.rows[row as usize].fields);
                }
                3=>{
                    let code=exact_plan::Code{offset:state[6],len:state[7]};
                    let hold=(result[0]!=u32::MAX).then(||self.slots[result[0] as usize]);
                    let pending=if result[1]==u32::MAX {""} else {
                        let (stream,source)=if result[2]==1 {(&fields,&routes.rows[row as usize].fields)}else{(&defaults,&routes.fields)};
                        let ord=stream.offsets.binary_search(&result[1]).unwrap();
                        let Expr::Ident(s,_)=&source[ord].value else {unreachable!()};
                        s.as_str()
                    };
                    self.b.route_guard_full(exact_plan::RoutesId(row),code,exact_plan::RoutesId(state[5]),
                        std::str::from_utf8(&label[..result[3] as usize]).unwrap(),&result[4..state[9] as usize],pending,hold);
                }
                _=>panic!("invalid route guard request"),
            }
            phase=cl_ffi::cl_routes_guards(1,phase,row,cursor,code.offset,code.len,form,
                &names.data,&parents,&excluded,name.as_bytes(),&resources.data,&requested.data,
                &slots.data,&defaults.data,&fields.data,&mut state,&mut schedule,&mut ledger,&mut result,&mut label).unwrap();
            if phase==0 {return Ok(())}
        }
    }
