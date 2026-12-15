let mut request=i_natural(it,m,cs,cdeps,opt_base,automatic_min,is_sole_flex,min_content_main);
let mut pending=None;
loop{
    let mut q=[0;61];
    flex_k::fx_i_natural(&request,&mut q).unwrap();
    match q[0]{
        0=>return None,
        1=>{
            if let Some(id)=pending{guard.set(n,id);}
            *it=SimpleItem::i_unpack(&q[1..]);
            break;
        }
        2=>{
            let value=patch::auto_min_for_opt_base(a,opt_base.unwrap(),ch,edges,size,max,cross_known,
                leaf_src.as_deref().map(|v|&**v),tree,space.env,cold.leaf_memos,depth)?;
            request[100]=value.raw() as u32;
        }
        3=>request[100]=simple_max_content_width(tree,ch,space.env,cold.leaf_memos,depth)?.raw() as u32,
        4=>{
            let mut probe=ConstraintSpace{writing:Writing::default(),env:space.env,new_formatting_context:true,
                percent_basis:item_basis,..Default::default()};
            if q[1]==1{probe.fixed[b]=Some((u(q[2]),Definite(true)));}
            if q[1]!=0{probe.available[b]=Available::Definite(u(q[2]));}
            probe.ignore_own_size[b]=q[3]!=0;
            it.set_obs_content_main(true);
            let id=resolve_flex_child_container(it,n,&probe,provisional,prev,ctx,cold,budget,depth)?;
            let (sz,ov,bl,pr,empty)=prebuilt_info(ctx.arena,id,cs);
            request[100..115].copy_from_slice(&i_loan(it,sz,ov,bl,pr,empty));pending=Some(id);
        }
        5|6=>{
            let known=core::array::from_fn(|j|(q[j+1]!=i32::MIN as u32).then_some(u(q[j+1])));
            let (min,max,h,bl)=measure_leaf_cached(tree,ch,leaf_src.as_ref()?.as_ref(),space.env,known,cold.leaf_memos)?;
            if q[0]==5{
                request[100..105].copy_from_slice(&[min.raw() as u32,max.raw() as u32,h.raw() as u32,bl.is_some() as u32,raw(bl)]);
            }else{
                request[115..119].copy_from_slice(&[1,h.raw() as u32,bl.is_some() as u32,raw(bl)]);
            }
        }
        7=>{ctx.arena.release(pending.unwrap());return None;}
        8=>{request[98]=block_has_only_abs_children(tree,cinfo.children) as u32;continue;}
        _=>unreachable!()
    }
    request[99]=1;
}
let hyp=it.hypothetical;
let base=it.base;
