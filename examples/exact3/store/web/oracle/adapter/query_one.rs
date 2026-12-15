        let mut s=[0;2];
        let (mut reply,mut answer)=(0,None);
        let (mut part,mut image)=(None,None);
        loop {
            match k::sw_query_one(&mut s,self.list.len() as u32,reply,false,answer.is_some(),0,0,0).unwrap(){
                0=>return Ok(None),
                1=>{
                    part=self.find(files,s[1] as usize,key)?;
                    reply=u32::from(part.is_some());
                }
                2=>image=Some(self.open_ahead(files,part.as_ref().unwrap())?),
                3=>{
                    let p=part.as_ref().unwrap();
                    let run=image.as_ref().unwrap();
                    let mut read=window(files,p,self,Some(run),true);
                    let mut requests=[(key,0)];
                    read.points(run,p.values!=0,&mut requests,std::slice::from_mut(&mut answer))?;
                    reply=match requests[0].1{HELD=>1,POINTED=>2,_=>0};
                }
                5=>return self.value(files,&answer.unwrap()).map(Some),
                6=>return Ok(answer),
                8=>return Err(damage("a pointer is missing")),
                _=>unreachable!()
            }
        }
