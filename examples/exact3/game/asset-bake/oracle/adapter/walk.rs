fn walk(dir:&Path,prefix:&str,out:&mut Vec<(String,Vec<u8>)>,seeds:Seeds)->Result<(),String>{
    let mut it=None;
    let mut status=0;
    let mut entry=Vec::new();
    let mut state=[0;8];
    let mut names=Vec::new();
    let mut offsets=Vec::new();
    let mut order=Vec::new();
    let mut scratch=Vec::new();
    let mut rel=String::new();
    let mut path=dir.to_owned();
    let mut bytes=Vec::new();
    let mut error=String::new();
    loop {
        let op=ab_bridge::ab_walk(&mut state,status,prefix.is_empty()&&seeds.has(Seed::WalkEntryError),
            &entry,&mut names,&mut offsets,&mut order,&mut scratch).unwrap();
        if op==7{
            names.resize((state[6]as usize).max(names.len()*2),0);
            let n=(state[7]as usize).max(order.len()*2);
            offsets.resize(n+1,0);
            order.resize(n,0);
            scratch.resize(n,0);
            continue;
        }
        entry.clear();
        status=0;
        let result=match op{
            0=>return Ok(()),
            1=>std::fs::read_dir(dir).map(|v|it=Some(v)),
            2=>match it.as_mut().unwrap().next(){
                None=>{status=2;Ok(())}
                Some(v)=>v.map(|v|entry=v.file_name().to_string_lossy().into_owned().into_bytes()),
            }
            3=>{
                let name=std::str::from_utf8(&names[state[4]as usize..state[5]as usize]).unwrap();
                path=dir.join(name);
                rel=format!("{prefix}{name}");
                if path.is_dir(){status=3;}
                Ok(())
            }
            4=>{
                if let Err(e)=walk(&path,&format!("{rel}/"),out,seeds){error=e;status=1;}
                Ok(())
            }
            5=>std::fs::read(&path).map(|v|bytes=v),
            6=>{it=None;Ok(())}
            8=>{out.push((std::mem::take(&mut rel),std::mem::take(&mut bytes)));Ok(())}
            253=>return Err(format!("{}: directory exceeds portable address range",dir.display())),
            254=>return Err(format!("{}: seeded directory entry error",dir.display())),
            255=>return Err(error),
            _=>unreachable!(),
        };
        if let Err(e)=result{status=1;error=format!("{}: {e}",path.display());}
    }
}
