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
    if crate::budget::import_loan(|state|laser_forma::forma_spend(state,current.len() as u64).unwrap())==0{
        settle(&[i],names,planned,cur,current,vocab,&mut again);
    }
}
fn settle(set:&[usize],names:&[String],planned:&mut [Planned],cur:&Folding,current:&str,vocab:&Vocab,again:&mut impl FnMut(&String,Taken)->Planned){
    let mut states=vec![[0;3];set.len()];
    let lines=split(current);
    let mut first=true;
    while laser_forma::forma_export_iteration(first,crate::budget::spent().is_some(),states.as_flattened_mut()).unwrap(){
        first=false;
        let plans:Vec<_>=set.iter().enumerate().map(|(k,&i)|pending(&planned[i],false,states[k][1])).collect();
        let members=select(&plans,false);
        if members.is_empty(){return}
        let ops:Vec<_>=members.iter().map(|&k|match &planned[set[k]]{
            Planned::Kind(_,ops)|Planned::Colour{ops,..}=>ops.as_slice(),_=>unreachable!()
        }).collect();
        let at=judged_on(current,cur.clone(),&ops,vocab);
        if crate::budget::spent().is_some(){return}
        let made=split(&at.text);
        let mut refused=at.refused.into_iter().peekable();
        for (slot,&k) in members.iter().enumerate(){
            let i=set[k];
            let p=&mut planned[i];
            let index=match p{Planned::Kind(index,_)|Planned::Colour{index,..}=>*index,_=>unreachable!()};
            let answer=if let Some((_,all))=refused.next_if(|(m,_)|*m==slot){
                let (id,msg)=all.first().map_or(("",""),|d|(d.id,d.message.as_str()));
                let why=crate::export::refs::receive(|dst|laser_forma::forma_export_refused(id.as_bytes(),msg.as_bytes(),dst).unwrap());
                Planned::Report(String::new(),String::from_utf8(why).unwrap())
            }else{
                let (a,b)=bounds(&cur.design.tokens[index]);
                let (x,y)=bounds(&at.folding.design.tokens[index]);
                let unchanged=laser_forma::forma_export_unchanged(current.as_bytes(),at.text.as_bytes(),&lines,&made,a,b,x,y).unwrap();
                again(&names[i],Taken{folding:&at.folding,unchanged,rounds:states[k][0]})
            };
            let equal=matches!((&*p,&answer),(Planned::Kind(_,a),Planned::Kind(_,b)) if matching(a,b));
            let action=laser_forma::forma_export_settle(tag(p),tag(&answer),equal,&mut states[k]).unwrap();
            match (action,p,answer){
                (0,_,_)=>{},
                (1,p,v)=>*p=v,
                (2,Planned::Colour{ops,..},_)=>ops.clear(),
                (3,Planned::Colour{ops,..},Planned::Pins(v))=>ops.extend(v),
                (4,Planned::Colour{why,..},Planned::Report(a,b))=>*why=Some((a,b)),
                _=>unreachable!()
            }
        }
    }
}
fn split(src:&str)->Vec<u32>{
    let mut lines=vec![0;256];
    loop{
        let n=laser_forma::forma_export_lines(src.as_bytes(),&mut lines).unwrap();
        if n!=u32::MAX{lines.truncate(n as usize);return lines}
        assert!(lines.len()<u32::MAX as usize);
        lines.resize((lines.len()*2).min(u32::MAX as usize),0)
    }
}
fn bounds(t:&crate::syntax::Token)->(u32,u32){
    (t.name.line,t.whens.last().map_or(t.name.line,|w|w.line))
}

// Kind plans contain only SetToken requests, with the insertion slot
// and comment unset. Keep every field so an added annotation counts too.
fn matching(a:&[Op],b:&[Op])->bool{
    let packet=|ops:&[Op]|serde_json::Value::Array(ops.iter().map(|op|{
        let Op::SetToken{name,when,value,at,comment}=op else{unreachable!()};
        serde_json::json!([name,when,value,at,comment])
    }).collect());
    crate::export_kinds::alike(&packet(a),&packet(b))
}
