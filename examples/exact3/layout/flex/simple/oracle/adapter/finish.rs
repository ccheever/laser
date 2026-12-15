let d=i_publish(s,calc,m,inner,n,cold.recording_obs(),prev_keep_serial,key.is_some(),proved,can_bookmark,kids.len(),&bounds);
let mut q=[0;24];
flex_k::fx_i_publish(&d,&mut q).unwrap();
budget.charge(q[6]);
#[cfg(debug_assertions)]{
    budget.layout_work.flex_items+=q[23];budget.layout_work.child_questions+=q[2];
}
let frag=Fragment{
    node,key:key.unwrap_or_default(),size,overflow:read_rect(&q[17..]),
    scroll:(q[8]!=0).then(||Box::new(ScrollGeometry{port:read_rect(&q[9..]),overflow:read_rect(&q[13..])})),
    proof:read_proof(q[7]),padding:outer(c_pad),border:c_border,baselines,children:placed,provisional,
    ..Default::default()
};
let id=if q[21]!=0{ctx.arena.insert(frag)}else{ctx.arena.insert_in_space(space,info.deps,info.hints,info.epoch,frag)};
if q[4]!=0{cold.set_last_serial(my_serial);}
if q[22]!=0{cold.record_bookmark(node,id,my_serial);}
Some(id)
