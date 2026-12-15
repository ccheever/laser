        let stop=self.stop();
        let mut encoder=Encoder::new(self.wide.clone());
        let mut state=[0;8];
        #[cfg(any(test,feature="observe"))]
        let mut last=None;
        for (key,mut value,hash,pointer) in rows {
            match crate::k::sw_transfer_row(&mut state,file,stop,out.total(),pointer && value.is_some(),value.as_deref().unwrap_or_default()).unwrap(){
                0=>(),
                1=>{
                    let p=Pointer{file:state[2] as u32,offset:state[3],length:state[4] as u32,checksum:state[5] as u32};
                    let apart=out.apart.as_mut().expect("a relocation appends values");
                    let (to,offset)=apart.copy(files,state[4],Copy::Value(p),Cause::Value)?;
                    #[cfg(any(test,feature="observe"))]
                    let destination=self.seeded_pointer(Pointer{file:to,offset,..p},&mut last).unwrap_or(Some(Pointer{file:to,offset,..p}));
                    #[cfg(not(any(test,feature="observe")))]
                    let destination=Some(Pointer{file:to,offset,..p});
                    let mut b=[0;20];
                    assert!(crate::k::sw_transfer_copied(&mut state,to,offset,destination.is_none(),&mut b).unwrap());
                    let Some(new)=destination else { continue };
                    changes.push(Change{key:key.clone(),file:state[6] as u32,bytes:-(state[4] as i64)});
                    changes.push(Change{key:key.clone(),file:state[7] as u32,bytes:state[4] as i64});
                    #[cfg(any(test,feature="observe"))]
                    if new.file!=to || new.offset!=offset || new.length!=p.length || new.checksum!=p.checksum {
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
