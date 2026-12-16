        let mut schedule=vec![0;arms.len()*5];
        let count=cl_ffi::cl_match_view(arms.len().try_into().unwrap(),order,&mut schedule).unwrap();
        let mut active=scope.clone();
        let mut otherwise=arm;
        let mut enclosing=parent;
        let mut depth=0;
        for row in schedule[..count as usize*5].chunks_exact(5) {
            while depth<row[3]{active.push_none();depth+=1;}
            // The one builder and reply log are private to this region.
            let sites=self.sites.is_some();
            let mut replies=Vec::with_capacity(12);
            let mut published=[u32::MAX;6];
            let mut condition=Code::default();
            let mut key=Code::default();
            let mut reserved:Option<(u32,Vec<ArmsId>)>=None;
            loop {
                let action=cl_ffi::cl_match_region(0,sites,&replies,&mut published).unwrap();
                if action==0 {
                    let (region,ids)=reserved.as_ref().unwrap();
                    assert_eq!(published,[condition.offset,key.offset,*region,
                        if sites {*region}else{u32::MAX},ids[0].0,ids[1].0]);
                    otherwise=Some(ArmsId(published[5]));
                    break
                }
                let reply=(|| -> Result<u32,LowerError> {
                    match action {
                        3=>{
                            condition=if row[0]==u32::MAX {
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
                            Ok(condition.offset)
                        }
                        7=>{
                            key=self.b.constant(&Value::Unit);
                            Ok(key.offset)
                        }
                        10=>{
                            let (id,ids)=self.b.region(RegionKind::When,enclosing,otherwise,row[4],condition,key,2);
                            reserved=Some((id.0,ids));
                            Ok(id.0)
                        }
                        12=>{
                            self.sites.as_mut().unwrap().region(tag,span,self.components.active_instance);
                            Ok(reserved.as_ref().unwrap().0)
                        }
                        15|16=>{
                            let slot=(action-15) as usize;
                            let id=reserved.as_ref().unwrap().1[slot];
                            if row[slot+1]!=u32::MAX {
                                let i=row[slot+1] as usize;
                                self.lower_match_arm_body(tag,i,&arms[i],&kind,subject,shared_subj,id,&active,locals,parent_tag)?;
                            }
                            Ok(id.0)
                        }
                        _=>panic!("invalid region action"),
                    }
                })();
                replies.extend([action,reply.as_ref().copied().unwrap_or(u32::MAX)]);
                if let Err(e)=reply {
                    assert_eq!(cl_ffi::cl_match_region(0,sites,&replies,&mut published).unwrap(),u32::MAX);
                    return Err(e)
                }
            }
            enclosing=None;
        }
        Ok(())
    }
