        let Some(def) = self.components.defs.get(&(name.to_owned(), context)) else {
            return component_error(1,name,"",span);
        };
        let component=def.component;
        let mut book=Occurrences::default();
        for p in &component.props {book.add(p.name.as_bytes());}
        for a in args {book.add(a.name.as_bytes());}
        let (ids,_)=book.resolve(false);
        let (keys,names)=ids.split_at(component.props.len());
        let mut props=Vec::new();
        let id=def.id;
        let ci=def.ci;
        for (i,&key) in keys.iter().enumerate(){
            props.extend([key,u32::from(def.props[i].is_some())+2*u32::from(def.action_props[i].is_some())]);
        }
        let mut jobs=vec![0;4+component.props.len()*3];
        let n=cl_ffi::ffi::cl_components_use(&props,&names,!children.is_empty(),
            self.sites.as_ref().is_some_and(|s|s.capture_uses),&mut vec![0;props.len()/2],&mut jobs).unwrap() as usize;
        let mut codes:Vec<exact_plan::Code>=Vec::new();
        let mut mapped=None;
        let mut action_bindings=Vec::new();
        let mut handle=None;
        for job in jobs[1..n].chunks_exact(3){
            if job[0]==0{
                let mut site=vec![];
                let mut spans=vec![];
                if jobs[0]&4!=0 {
                    let end=self.sites.as_ref().unwrap().extents.get(&span).copied().unwrap_or(span);
                    for s in [span,end] {
                        site.extend([s.line,s.col,s.end_col,s.source_id,spans.len() as u32]);
                        spans.push(s);
                    }
                }
                let inputs:Vec<_>=codes.iter().flat_map(|e|[e.offset,e.len]).collect();
                let mut dst=vec![0;8+inputs.len()];
                let plan=self.b.plan();
                assert_eq!(cl_ffi::ffi::cl_components_plan_use(1,0,id.0,parent.map_or(u32::MAX,|p|p.0),
                    arm.map_or(u32::MAX,|a|a.0),order,plan.args.len() as u32,&plan.code,&inputs,&site,&mut dst).unwrap(),1);
                if dst[6]!=u32::MAX {mapped=Some((spans[dst[6] as usize],spans[dst[7] as usize]));}
                let args=ArgsRange{start:dst[4],len:dst[5]};
                let bodies:Vec<_>=dst[8..].chunks_exact(2).map(|p|exact_plan::Code{offset:p[0],len:p[1]}).collect();
                let row=ComponentUsesRow{def:ComponentDefsId(dst[0]),parent:parent.map(|_|NodesId(dst[1])),
                    arm:arm.map(|_|ArmsId(dst[2])),order:dst[3],args};
                handle=Some(self.b.component_use(row,&bodies));
                continue;
            }
            let prop=&component.props[job[1] as usize].name;
            let Some(arg)=args.get(job[2] as usize) else{
                return component_error(job[0]+1,name,prop,span);
            };
            if job[0]==1 {
                let (body,actual)=self.typed_code(&arg.value,scope,locals)?;
                let expected=&self.types.components[ci].props[job[1] as usize];
                let (facts,types)=checked_values([&actual,expected]);
                // The pinned component builder takes the original body for
                // either valid carrier. Failed or missing checks cannot bind.
                let result=cl_ffi::ffi::cl_components_checked(1,ci as u32,self.components.active_instance.unwrap_or(0),
                    0,job[1],job[2],facts[0][0],facts[1][0],&types).unwrap();
                assert!(result<=1);
                codes.push(body);
                continue;
            }
            let Some((action,curried))=crate::components_frames::split_action_arg(&arg.value) else{
                return component_error(4,name,prop,arg.span);
            };
            let Some(&i)=self.action_names.get(action) else{
                return component_error(5,name,action,arg.span);
            };
            let target=self.actions[i];
            let mut bound=Vec::new();
            for (position,expr) in curried.iter().enumerate() {
                let (body,actual)=self.typed_code(expr,scope,locals)?;
                if let Some(expected)=self.types.components[0].actions.get(i).and_then(|args|args.get(position)){
                    let (facts,types)=checked_values([&actual,expected]);
                    let result=cl_ffi::ffi::cl_components_checked(1,ci as u32,self.components.active_instance.unwrap_or(0),
                        job[1],position as u32,job[2],facts[0][0],facts[1][0],&types).unwrap();
                    assert!(result<=1);
                }
                bound.push(body);
            }
            action_bindings.push((target,bound));
        }
        let use_id=handle.expect("component binding schedule");
        let slot_arm = if jobs[0]&1!=0 {
