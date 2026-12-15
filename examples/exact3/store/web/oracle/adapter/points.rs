        #[cfg(test)]
        let (no_filter,long_holds)=(defect==Defect::NoFilter,defect==Defect::LongBlockHolds);
        #[cfg(not(test))]
        let (no_filter,long_holds)=(false,false);
        let mut path=Path{wide,..Path::default()};
        let mut c=[0;6];
        let count=requests.len() as u32;
        let mut op=k::sw_run_points(&mut c,count,&[],&[],&[],0,false,false,false,no_filter,long_holds).unwrap();
        loop {
            match op {
                0=>return Ok(()),
                1=>{
                    let key=requests[c[0] as usize].0;
                    let found=self.seek(files,&mut path,Seek::Key(key),true,#[cfg(test)] defect)?;
                    op=k::sw_run_points(&mut c,count,&[],&[],&[],0,false,found,false,no_filter,long_holds).unwrap();
                }
                6=>{
                    let (block,next)=path.block().ok_or_else(invalid)?;
                    let mut hit=false;
                    loop{
                        let key=requests.get(c[2] as usize).map_or(&[][..],|p|p.0);
                        op=k::sw_run_points(&mut c,count,key,block.first,next.unwrap_or_default(),block.length,next.is_some(),true,hit,no_filter,long_holds).unwrap();
                        match op{
                            0|1=>break,
                            2=>(),
                            3=>hit=admits(block.filter,requests[c[4] as usize].0),
                            4=>for row in &mut requests[c[3] as usize..c[2] as usize]{row.1=HELD;},
                            5=>{
                                let group=&mut requests[c[0] as usize..c[3] as usize];
                                let source=(next,path.wide.as_deref(),None);
                                #[cfg(unix)]
                                read(files,&block,source,group,answers)?;
                                #[cfg(not(unix))]
                                self.read_points(files,&block,source,group,answers,#[cfg(test)] defect)?;
                            }
                            _=>unreachable!(),
                        }
                    }
                }
                _=>unreachable!()
            }
        }
