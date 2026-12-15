        let mut schedule=vec![0;arms.len()*5];
        let count=cl_ffi::cl_match_view(arms.len().try_into().unwrap(),order,&mut schedule).unwrap();
        let mut active=scope.clone();
        let mut otherwise=arm;
        let mut enclosing=parent;
        let mut depth=0;
        for row in schedule[..count as usize*5].chunks_exact(5) {
            while depth<row[3]{active.push_none();depth+=1;}
            let condition=if row[0]==u32::MAX {
                self.b.constant(&Value::Bool(true))
            }else{
                let mut asm=Asm::new();
                let mut lcl=locals;
                emit_pattern_cond(self,&mut asm,&kind,&arms[row[0] as usize].pattern,&active,&mut lcl,&mut |l,asm,sc,lc|{
                    if let Some(row)=shared_subj {asm.load_derive(row);Ok(())}
                    else {expr::compile(l,asm,subject,sc,lc).map(|_|())}
                })?;
                self.b.code(asm)
            };
            let plan_arms=self.match_region(tag,span,enclosing,otherwise,row[4],condition);
            for (id,&index) in plan_arms.iter().zip(&row[1..3]) {
                if index==u32::MAX {continue}
                let i=index as usize;
                self.lower_match_arm_body(tag,i,&arms[i],&kind,subject,shared_subj,*id,&active,locals,parent_tag)?;
            }
            otherwise=Some(plan_arms[1]);
            enclosing=None;
        }
        Ok(())
    }
