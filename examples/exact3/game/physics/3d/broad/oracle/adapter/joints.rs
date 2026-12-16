fn joint_key(e:EntityKey)->u64{
    u64::from(e.index)<<32|u64::from(e.generation)
}

fn joint_input(index:u32,row:Option<(Entity,Joint3D)>)->kp::P3JointInput {
    if let Some((e,j))=row{
        kp::P3JointInput{entity:joint_key(EntityKey::from_entity(e)),first:joint_key(j.endpoints[0]),
            second:joint_key(j.endpoints[1]),present:1}
    }else{
        kp::P3JointInput{entity:u64::from(index)<<32,first:0,second:0,present:0}
    }
}

pub(super) fn joint_update(read:&JointRead<Joint3D>,prior:&mut Vec<(Entity,Joint3D)>,known:bool,limit:u32,
    mut event:impl FnMut(Entity,Joint3D,bool,ManifoldKey))->Result<(),StepError>{
    let mut values:Vec<_>=prior.iter().copied().map(Some).collect();
    let mut rows:Vec<_>=values.iter().map(|r|joint_input(0,*r)).collect();
    let mode=match read{
        JointRead::Unread=>0,
        JointRead::All(all)=>{
            values.extend(all.iter().copied().map(Some));
            rows.extend(all.iter().map(|r|joint_input(0,Some(*r))));
            1
        }
        JointRead::Marked(changes)=>{
            values.extend(changes.iter().map(|r|r.1));
            rows.extend(changes.iter().map(|(i,r)|joint_input(*i,*r)));
            2
        }
    };
    let mut order=vec![0;rows.len()];
    let mut events=vec![kp::P3JointAction{low:0,high:0,slot:0,add:0,low_part:0,high_part:0};rows.len()];
    let r=kp::p3_broad_joint_apply(mode,prior.len().try_into().unwrap(),rows.len().try_into().unwrap(),
        limit,known,&rows,&mut order,&mut events).unwrap();
    match r.status{
        0=>{}
        1=>return Err(StepError::Invalid("pair endpoints")),
        2=>return Err(StepError::Capacity{field:"max_entity_slots",required:r.required,limit:u64::from(limit)}),
        code=>panic!("joint loan refused: {code}"),
    }
    let key=|v:u64|EntityKey{index:(v>>32) as u32,generation:v as u32};
    for change in &events[..r.actions as usize]{
        let (e,j)=values[change.slot as usize].unwrap();
        let k=ManifoldKey{low:key(change.low),high:key(change.high),low_subshape:change.low_part,high_subshape:change.high_part};
        event(e,j,change.add==1,k);
    }
    prior.clear();
    prior.extend(order[..r.count as usize].iter().map(|&slot|values[slot as usize].unwrap()));
    Ok(())
}
