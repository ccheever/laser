        let mut s=[0,*at as u32];
        let (mut reply,mut header,mut bound)=(0,0,0);
        let (mut part,mut image)=(None,None);
        loop {
            let op=k::sw_query_one(&mut s,self.list.len() as u32,reply,true,false,header,bound,self.read_room()).unwrap();
            *at=s[1] as usize;
            match op{
                0=>return Ok(Some(false)),
                1=>{
                    part=self.find(files,*at,key)?;
                    reply=match &part{
                        None=>0,
                        Some(p) if self.opened.borrow().contains_key(&(p.file,p.offset))=>2,
                        Some(p)=>{header=self.header_read(p.file);1}
                    };
                }
                2=>{
                    let run=self.open(files,part.as_ref().unwrap())?;
                    bound=run.index_read_bound();
                    image=Some(run);
                }
                4=>{
                    #[cfg(any(test,feature="observe"))]
                    {let mut counts=self.counts.get();counts.delete_probes+=1;self.counts.set(counts);}
                    let mut path=crate::run::Path::default();
                    let run=image.as_ref().unwrap();
                    let mut read=window(files,part.as_ref().unwrap(),self,Some(run),false);
                    let result=run.may_hold(&mut read,&mut path,key,
                        #[cfg(test)]
                        Defect::None);
                    reply=u32::from(read.settle(result)?);
                }
                6=>return Ok(Some(true)),
                7=>{self.read_stalled.set(true);return Ok(None)}
                _=>unreachable!()
            }
        }
