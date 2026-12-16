    let positions=dialed.reported.iter().map(|(t,..)|route[3*place(t)+1]).collect::<Vec<_>>();
    let mut ids=vec![0;positions.len()+unmapped.len()];
    let n=laser_forma::forma_export_reports(u32::try_from(unmapped.len()).unwrap(),&positions,&mut ids).unwrap();
    assert_eq!(n as usize,ids.len());
    for (token,block,why) in &dialed.reported{
        report(&mut unmapped,&names[place(token)],block,why.clone())
    }
    let mut pool=unmapped.into_iter().map(Some).collect::<Vec<_>>();
    let mut unmapped=ids.into_iter().map(|id|pool[id as usize].take().unwrap()).collect::<Vec<_>>();
    for (name,block,why) in &dialed.refused{report(&mut unmapped,name,block,why.clone())}
    accepted.extend(dialed.fallback);
    let (mut ops,mut dials)=(dialed.ops,dialed.changes);
    let members=accepted.iter().filter_map(|(_,o)|(!o.is_empty()).then_some(o.as_slice())).collect::<Vec<_>>();
    let judged=crate::edit::stepped_all(current,&ops,vocab).and_then(|base|crate::export_batch::judged(&base,&members,vocab));
    if let Some(why)=crate::budget::spent(){return Err(refuse(why))}
    let refused=judged.as_ref().map(|j|j.refused.iter().map(|(k,_)|u32::try_from(*k).unwrap()).collect::<Vec<_>>()).unwrap_or_default();
    let nonempty=accepted.iter().map(|(_,ops)|u8::from(!ops.is_empty())).collect::<Vec<_>>();
    let counts=dials.iter().map(|d|u32::try_from(d.from.len()).unwrap()).collect::<Vec<_>>();
    let mut actions=vec![0;accepted.len()];
    let mapped=laser_forma::forma_export_reimport_against(&nonempty,u32::try_from(dialed.kept).unwrap(),&counts,&refused,judged.is_ok(),&mut actions).unwrap();
    assert_ne!(mapped,u32::MAX);
    for ((name,token_ops),action) in accepted.into_iter().zip(actions){
        if action==0{ops.extend(token_ops);continue}
        let errors=match &judged{
            Ok(j)=>&j.refused[action as usize-1].1,
            Err(all)=>all
        };
        let (id,msg)=errors.first().map_or(("",""),|d|(d.id,d.message.as_str()));
        let text=refs::receive(|dst|laser_forma::forma_export_joint_error(id.as_bytes(),msg.as_bytes(),dst).unwrap());
        report(&mut unmapped,&name,"",String::from_utf8(text).unwrap())
    }
    let mapped=mapped as usize;
