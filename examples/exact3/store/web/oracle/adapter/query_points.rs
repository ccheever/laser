        let mut s=[0;8];
        let mut pending=Vec::new();
        let (mut position,mut size)=(0,0);
        loop{
            let op=k::sw_query_batch(&mut s,self.list.len() as u32,requests.len() as u32,position,HELD as u64,size).unwrap();
            match op{
                0=>return Ok(()),
                1=>{
                    let run=&self.list[s[1] as usize];
                    let mut point=|files:&mut _,part:&Part,group:&mut [(&[u8],usize)]|{
                        let image=self.open_ahead(files,part)?;
                        let mut read=window(files,part,self,Some(&image),true);
                        read.points(&image,part.values!=0,group,answers)
                    };
                    if let Some(parts)=&*run.held.borrow(){
                        groups(parts,requests,|part,group|point(files,part,group))?;
                    }else{
                        let io=PageIo{parts:self,files,out:None};
                        Table::new(io).groups(run.root,requests,&mut |io,part,group|point(io.files,part,group))?;
                    }
                }
                2=>position=requests[s[2] as usize].1 as u64,
                3=>{
                    requests[s[2] as usize].1=HELD;
                    size=answers[s[7] as usize].as_deref().map_or(0,value_bytes);
                }
                4|8=>{
                    self.gather_window(files,answers,&mut pending,s[6]!=0)?;
                    pending.clear();
                }
                5=>pending.push(s[7] as usize),
                6=>(),
                7=>{
                    requests.retain(|&(_,p)|k::sw_query_retain(p as u64,HELD as u64).unwrap());
                    assert_eq!(requests.len(),s[3] as usize);
                }
                _=>unreachable!()
            }
        }
