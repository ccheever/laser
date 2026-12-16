        let stop=self.stop();
        let mut encoder=Encoder::new(self.wide.clone());
        let mut state=[0;4];
        let mut p=crate::k::sw_value_pointer().unwrap();
        #[cfg(any(test,feature="observe"))]
        let mut last=None;
        for (key,mut value,hash,pointer) in rows {
            match crate::k::sw_transfer_row(&mut state,&mut p,file,stop,out.total(),pointer && value.is_some(),value.as_deref().unwrap_or_default()).unwrap(){
                0=>(),
                1=>{
                    let apart=out.apart.as_mut().expect("a relocation appends values");
                    let (to,offset)=apart.copy(files,u64::from(p.length),Copy::Value(p),Cause::Value)?;
                    #[cfg(any(test,feature="observe"))]
                    let seeded=self.seeded_pointer(Pointer{file:to,offset,..p},&mut last);
                    #[cfg(not(any(test,feature="observe")))]
                    let seeded:Option<Option<Pointer>>=None;
                    let mut b=[0;20];
                    assert!(crate::k::sw_transfer_copied(&mut state,&mut p,to,offset,seeded==Some(None),&mut b).unwrap());
                    if seeded==Some(None) { continue }
                    changes.push(Change{key:key.clone(),file:state[2] as u32,bytes:-i64::from(p.length)});
                    changes.push(Change{key:key.clone(),file:state[3] as u32,bytes:i64::from(p.length)});
                    if let Some(Some(new))=seeded {
                        b.copy_from_slice(&new.encode());
                    }
                    value=Some(b.to_vec());
                }
                2=>return Err(crate::format::damage("a pointer is not 20 bytes")),
                _=>unreachable!()
            }
            encoder.push(&key,value.as_deref(),hash,pointer)?;
        }
        #[cfg(any(test,feature="observe"))]
        let unconfirmed=self.seed==super::Seed::Unconfirmed;
        #[cfg(not(any(test,feature="observe")))]
        let unconfirmed=false;
        if !crate::k::sw_transfer_rewrite(&state,unconfirmed).unwrap(){return Ok((None,state[0]==0,0))}
        let (bytes,mut new,summary)=encoder.finish(0)?;
        self.count_built(new.rows);
        (new.file,new.offset)=out.append(files,&bytes,Cause::Part)?;
        self.save_summary(&new,summary);
        Ok((Some(new),state[0]==0,state[1]))
