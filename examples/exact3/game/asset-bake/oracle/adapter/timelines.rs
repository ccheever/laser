fn collect_sheets(rows:impl Iterator<Item=(String,String,Sheet)>)->Result<Vec<(String,(String,Sheet))>,(String,String)>{
    let mut rows=rows.map(Some).collect::<Vec<_>>();
    let n=rows.len();
    let mut names=vec![];
    let mut ranges=vec![];
    for (_,group,_) in rows.iter().flatten(){
        let p=names.len();
        names.extend(group.as_bytes());
        ranges.extend([p as u32,names.len()as u32]);
    }
    let mut order=vec![0;n];
    let mut previous=vec![0;n];
    let size=ab_bridge::ab_timelines(&names,&ranges,&mut order,&mut vec![0;n],&mut previous).unwrap();
    for (i,p) in previous.into_iter().enumerate(){
        if p==u32::MAX{continue;}
        let (file,_,next)=rows[i].take().unwrap();
        let (prior,_,target)=rows[p as usize].as_mut().unwrap();
        join(target,next).map_err(|why|(file,render(|dst|ab_bridge::ab_compared(why.as_bytes(),prior.as_bytes(),dst).unwrap())))?;
    }
    Ok(order[..size as usize].iter().map(|i|{
        let (file,group,sheet)=rows[*i as usize].take().unwrap();
        (group,(file,sheet))
    }).collect())
}
