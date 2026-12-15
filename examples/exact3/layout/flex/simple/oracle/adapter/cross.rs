let mut state=i_cross(tree,it,m,guard.ids[idx].is_some(),LINE_CROSS);
let mut pending=None;
loop{
    let mut q=[0;61];
    flex_k::fx_i_cross(&state,&mut q).unwrap();
    match q[0]{
        0=>return None,
        1=>{
            if let Some(id)=pending{guard.set(idx,id);}
            *it=SimpleItem::i_unpack(&q[1..]);break;
        }
        2=>{
            let stretch=(q[2]!=i32::MIN as u32).then_some(u(q[2]));
            let sub=child_layout_space(space.env,item_basis,c_inner,c_definite,a,b,it,u(q[1]),stretch);
            let id=resolve_flex_child_container(it,idx,&sub,provisional,prev,ctx,cold,budget,depth)?;
            let (sz,ov,bl,pr,empty)=prebuilt_info(ctx.arena,id,tree.style(it.node));
            pending=Some(id);
            state[98..113].copy_from_slice(&i_loan(it,sz,ov,bl,pr,empty));
        }
        3=>{
            measure_leaf_cross(a,col_max_content,it,tree,space.env,cold.leaf_memos)?;
            state[113..].copy_from_slice(&support::i_pack(it));
        }
        4=>{ctx.arena.release(pending.unwrap());return None;}
        5=>{state[96]=reads_incoming_percent(tree,it.node,b,q[1] as u8) as u32;continue;}
        _=>unreachable!()
    }
    state[97]=1;
}
