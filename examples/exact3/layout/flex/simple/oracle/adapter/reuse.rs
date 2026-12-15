let mut d=[cold.has_patched(it.node) as u32,prev.is_some() as u32,head[4],0];
let mut q=[0;3];
flex_k::fx_i_reuse(&d,&mut q).unwrap();
let mut reused=None;
if q[0]!=0{
    reused=ctx.arena.reuse_child_if_matches(prev.unwrap(),idx,it.node,tree.epoch(it.node),
        &child_space,tree.deps(it.node),tree.hints(it.node));
    d[3]=reused.is_some() as u32;
    flex_k::fx_i_reuse(&d,&mut q).unwrap();
}
it.set_obs_reused_prev(q[1]!=0);
it.obs_serial=if q[2]!=0{cold.alloc_serial()}else{0};
let cid=if q[1]!=0{reused.unwrap()}else{
    ctx.arena.insert_leaf_in_space(&child_space,tree.deps(it.node),tree.hints(it.node),tree.epoch(it.node),it.node,
        LayoutSize{width:w,height:h},it.padding,it.border,bls,(p[15]!=0).then_some(ZERO),cproof)
};
(cid,cov,bls,cproof)
};
