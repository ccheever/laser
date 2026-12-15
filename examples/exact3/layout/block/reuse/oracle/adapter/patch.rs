use super::*;
pub(super) fn patch(node:NodeKey,p:&ConstraintSpace,key:Option<(SpaceId,Epoch)>,i:&NodeInfo<'_>,pf:FragmentId,
        ctx:&StepContext<'_>,cold:&mut ColdContext<'_>,b:&mut Budget,depth:u8,a:Allow)->Option<FragmentId>{
    let t=ctx.tree;let calc=t.calc_table();let s=i.style;let kids=i.children;let n=kids.len() as u32;
    let m=Metrics::new(s,p,calc).ok()?;
    if !container(&m,s,p,separated(t,node,p,s)){return None}
    let width=m.used(0,Z);let inner=m.inner(0)?;let basis=[Some(inner),None];
    let (space,mut list)=ctx.arena.with(pf,|f|{
        let ok=yes(&[46,node.index,node.generation,f.node.index,f.node.generation,n,f.children.len() as u32,
            i.style_epoch.0 as u32,(i.style_epoch.0>>32) as u32,f.key.1.0 as u32,(f.key.1.0>>32) as u32,
            (f.padding==m.padding) as u32,(f.border==s.border) as u32,w(f.size.width),w(width),f.proof as u32,
            (f.provisional==ctx.provisional) as u32,f.out_of_flow.len() as u32,w(f.overflow.x),w(f.overflow.y),
            w(f.overflow.width),w(f.overflow.height),w(f.size.height)]);
        ok.then(||(f.key.0,f.children.clone()))
    })?;
    if ctx.arena.space(space)!=p.normalize_for(i.deps,i.hints){return None}
    let mut idx=0;let mut first=None;let mut last=0;
    while let Some(&ch)=kids.get(idx){
        let p=list.get(idx)?;
        let d=ctx.arena.with(p.fragment,|f|reuse(&dirty_row(first,last,idx,cold.has_patched(ch),f.node,ch,f.key.1,t.epoch(ch))));
        if d[0]==0{return None}
        first=(d[1]!=0).then_some(d[2] as usize);last=d[3] as usize;idx=d[4] as usize;
    }
    let first=first? as u32;
    if reuse(&[48,n,first,b.remaining])[1]==0{return None}
    let init=reuse(&[23,first,list.len() as u32,n,0]);
    let start=origin(ctx.arena,t,kids,&list,&m,&init)?;
    let mut cursor=wide(&start);let mut pending=pair(&start[2..]);
    let rec=cold.recording_obs();
    let serial=cold.prev_serial(node);
    let mut touched=0;
    idx=first as usize;
    loop{
        let d=reuse(&[50,1,n,rec as u32,serial.is_some() as u32,0,0,idx as u32,last as u32]);
        if d[1]==0{return None}
        if d[3]==0{break}
        let ch=kids[idx];let ci=t.node_info(ch);let cs=ci.style;
        if !child_style_ok(cs){return None}
        let margins=block_margins(cs,basis[0],calc).ok()?;
        let offer=child_offer(margins,cursor,pending,inner,cs,ci.has_leaf);
        if offer[5]==0{return None}
        let base=u(offer[2]);let strut=pair(&offer);let bfc=offer[4]!=0;
        let (y,h,end)=if d[3]==1{
            let q=make_offer(&ci,&offer,basis,p,t)?;
            let f=solve(ch,&ci,&q,idx,1,&list,ctx,cold,b,depth,a)?;
            let pos=pt(&reuse(&offset_row(m.start.x,margins,base,strut,bfc,f.off,false)));
            let ok=ctx.arena.with(f.id,|frag|child_placed_ok(frag,cs,margins,pos.x,inner,m.start.x));
            if !ok{ctx.arena.release(f.id);return None}
            if rec{observe(cold,node,serial?,ch,cs,&f)}
            list.replace(ctx.arena,idx,PlacedChild{offset:pos,fragment:f.id});
            ctx.arena.release(f.id);(pos.y,f.size.height,f.end)
        }else{
            let old=*list.get(idx)?;
            let (space,ok,h,end,off)=ctx.arena.with(old.fragment,|f|(f.key.0,child_placed_ok(f,cs,margins,old.offset.x,inner,m.start.x),
                f.size.height,f.end_margin_strut,f.bfc_block_offset));
            let pos=pt(&reuse(&offset_row(m.start.x,margins,base,strut,bfc,off,false)));
            let incoming=if bfc{strut}else{ctx.arena.space(space).margin_strut};
            match route(5,ok,true,bfc,incoming,strut,idx,old.offset.y,pos.y,b.remaining,list.len()){
                0=>return None,1=>break,2=>list.replace(ctx.arena,idx,PlacedChild{offset:pos,fragment:old.fragment}),_=>unreachable!()
            }
            (pos.y,h,end)
        };
        let adv=reuse(&advance_row(cursor,y,base,h,end,margins.bottom,idx));
        cursor=wide(&adv);pending=pair(&adv[2..]);idx=adv[4] as usize;touched=adv[4]-first
    }
    let (height,bl)=end_layout(ctx,kids,&list,&m,init[4] as usize)?;
    b.charge(reuse(&[49,touched])[0]);
    let d=reuse(&[41,1,0,w(p.margin_strut.positive),w(p.margin_strut.negative),p.bfc_offset.is_some() as u32,opt(p.bfc_offset.map(|p|p.y))]);
    let id=publish(ctx,i,p,key,Fragment{node,size:LayoutSize{width,height},children:list,padding:m.padding,border:s.border,
        baselines:bl,overflow:LayoutRect{width,height,..Default::default()},bfc_block_offset:Some(u(d[3])),
        proof:proof(d[4]),provisional:ctx.provisional,..Default::default()});
    if rec{cold.set_last_serial(serial?);cold.record_bookmark(node,id,serial?)}
    Some(id)
}
