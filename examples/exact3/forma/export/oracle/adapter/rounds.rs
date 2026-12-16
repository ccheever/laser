fn tag(p:&Planned)->u32{
    match p{
        Planned::Report(..)=>0,Planned::Unchanged=>1,Planned::Kind(..)=>2,
        Planned::Colour{..}=>3,Planned::Cleared=>4,Planned::Done=>5,Planned::Pins(_)=>6
    }
}
fn pending(p:&Planned,split:bool,refused:u32)->u32{
    match p{
        Planned::Kind(_,ops)=>u32::from(!ops.is_empty())|(refused<<3),
        Planned::Colour{ops,why,dial,..}=>2*u32::from(!ops.is_empty())|((why.is_some() as u32)<<2)|(refused<<3)|(((split&&dial.is_some()) as u32)<<4),
        _=>0
    }
}
fn select(plans:&[u32],alone:bool)->Vec<usize>{
    let mut ids=vec![0;plans.len()];
    let n=laser_forma::forma_export_rounds(plans,alone,&mut ids).unwrap();
    ids[..n as usize].iter().map(|&i|i as usize).collect()
}
pub(crate) fn rounds(names:&[String],planned:&mut [Planned],cur:&Folding,current:&str,vocab:&Vocab,mut again:impl FnMut(&String,Taken)->Planned)->Vec<usize>{
    let plans:Vec<_>=planned.iter().map(|p|pending(p,true,0)).collect();
    let set=select(&plans,false);
    settle(&set,names,planned,cur,current,vocab,&mut again);
    select(&plans,true)
}
pub(crate) fn settle_alone(i:usize,names:&[String],planned:&mut [Planned],cur:&Folding,current:&str,vocab:&Vocab,mut again:impl FnMut(&String,Taken)->Planned){
    if crate::budget::spend(current.len() as u64).is_ok(){
        settle(&[i],names,planned,cur,current,vocab,&mut again);
    }
}
fn settle(set:&[usize],names:&[String],planned:&mut [Planned],cur:&Folding,current:&str,vocab:&Vocab,again:&mut impl FnMut(&String,Taken)->Planned){
    let mut states=vec![[0;3];set.len()];
    let lines:Vec<_>=current.split('\n').collect();
    while crate::budget::spent().is_none(){
        let plans:Vec<_>=set.iter().enumerate().map(|(k,&i)|pending(&planned[i],false,states[k][1])).collect();
        let members=select(&plans,false);
        if members.is_empty(){return}
        let ops:Vec<_>=members.iter().map(|&k|match &planned[set[k]]{
            Planned::Kind(_,ops)|Planned::Colour{ops,..}=>ops.as_slice(),_=>unreachable!()
        }).collect();
        let at=judged_on(current,cur.clone(),&ops,vocab);
        if crate::budget::spent().is_some(){return}
        let made:Vec<_>=at.text.split('\n').collect();
        let mut refused=at.refused.into_iter().peekable();
        let mut moved=0;
        for (slot,&k) in members.iter().enumerate(){
            let i=set[k];
            let p=&mut planned[i];
            let index=match p{Planned::Kind(index,_)|Planned::Colour{index,..}=>*index,_=>unreachable!()};
            let answer=if let Some((_,all))=refused.next_if(|(m,_)|*m==slot){
                let first=all.first().map_or(String::new(),|d|format!("{}: {}",d.id,d.message));
                Planned::Report(String::new(),format!("the design would refuse it ({first})"))
            }else{
                let unchanged=block(&lines,&cur.design.tokens[index])==block(&made,&at.folding.design.tokens[index]);
                again(&names[i],Taken{folding:&at.folding,unchanged,rounds:states[k][0]})
            };
            let equal=matches!((&*p,&answer),(Planned::Kind(_,a),Planned::Kind(_,b)) if a==b);
            states[k][2]=0;
            let action=laser_forma::forma_export_settle(tag(p),tag(&answer),equal,&mut states[k]).unwrap();
            moved|=states[k][2];
            match (action,p,answer){
                (0,_,_)=>{},
                (1,p,v)=>*p=v,
                (2,Planned::Colour{ops,..},_)=>ops.clear(),
                (3,Planned::Colour{ops,..},Planned::Pins(v))=>ops.extend(v),
                (4,Planned::Colour{why,..},Planned::Report(a,b))=>*why=Some((a,b)),
                _=>unreachable!()
            }
        }
        if moved==0{return}
    }
}
