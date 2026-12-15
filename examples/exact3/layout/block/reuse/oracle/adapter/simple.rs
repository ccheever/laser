mod patch;
use exact_layout::*;
use crate::geometry::*;
use crate::resume::*;
#[cfg(exact_core_no_std)]
use crate::no_std_prelude::*;

type Allow=[bool;3];
fn child_solver_for(s:&BoxStyle)->Solver{
    match reuse(&[5,s.display as u32])[0]{0=>Solver::Block,1=>Solver::Flex,2=>Solver::Grid,_=>unreachable!()}
}
fn info(op:u32,i:&NodeInfo<'_>,depth:u8,a:Allow)->[u32;40]{info_row(op,i,depth,a[0],a[1],a[2])}
fn simple_child_ok(t:&dyn LayoutTree,ch:NodeKey,i:&NodeInfo<'_>,depth:u8,a:Allow)->bool{
    let mut r=info(7,i,depth,a);
    r[30]=t.text_style(ch).properties.is_some() as u32;
    if reuse(&[52,r[1],r[23],r[24],r[29],r[21]])[0]!=0{
        r[31]=t.leaf_source(ch).flatten().is_some_and(|src|src.natural_block_is_final()) as u32;
    }
    yes(&r)
}
fn include(acc:&mut LayoutRect,b:LayoutRect,p:LayoutPoint){*acc=rect(&reuse(&rect_row(*acc,b,p)))}
fn edge(a:U,b:U,c:U,d:U)->U{u(reuse(&[37,w(a),w(b),w(c),w(d)])[0])}
fn edges(p:LayoutSides,b:LayoutSides)->[U;2]{
    [edge(p.left,p.right,b.left,b.right),edge(p.top,p.bottom,b.top,b.bottom)]
}
fn proof(v:u32)->HeightProof{if v!=0{HeightProof::Definite}else{HeightProof::Measured}}
fn publish(ctx:&StepContext<'_>,i:&NodeInfo<'_>,p:&ConstraintSpace,key:Option<(SpaceId,Epoch)>,mut f:Fragment)->FragmentId{
    match key{
        Some(k)=>{f.key=k;ctx.arena.insert(f)},
        None=>ctx.arena.insert_in_space(p,i.deps,i.hints,i.epoch,f)
    }
}
fn make_offer(i:&NodeInfo<'_>,v:&Reply,basis:[Option<U>;2],p:&ConstraintSpace,t:&dyn LayoutTree)->Option<ConstraintSpace>{
    let mut q=question(v,basis,p);
    if yes(&[51,i.children.len() as u32,i.has_leaf as u32,leaf_tag(i.style.leaf_sizing)]){
        if resolve_length(i.style.size[0],basis[0],t.calc_table()).ok()?.is_none(){q.fixed[0]=Some((u(v[3]),Definite(true)))}
    }
    Some(q)
}
fn child_measure(ch:NodeKey,i:&NodeInfo<'_>,q:&ConstraintSpace,ctx:&StepContext<'_>,cold:&mut ColdContext<'_>)->Option<FragmentId>{
    let s=i.style;
    let calc=ctx.tree.calc_table();
    let basis=q.percent_basis;
    let pad=sides(s.padding,basis[0],calc).ok()?;
    let b=s.padding_edge_inset();
    let e=edges(pad,b);
    let mut limits=[[0;16];2];
    for a in 0..2{
        let min=resolve_length(s.min_size[a],basis[a],calc).ok()?;
        let max=resolve_length(s.max_size[a],basis[a],calc).ok()?;
        let spec=resolve_length(s.size[a],basis[a],calc).ok()?;
        let fixed=q.fixed[a].map(|p|p.0);
        limits[a]=reuse(&[38,s.box_sizing as u32,w(e[a]),min.is_some() as u32,opt(min),max.is_some() as u32,opt(max),
            spec.is_some() as u32,opt(spec),fixed.is_some() as u32,opt(fixed)]);
    }
    let [x,y]=limits;
    let mut known=[(x[2]!=0).then_some(u(x[3])),(y[2]!=0).then_some(u(y[3]))];
    let src=ctx.tree.leaf_source(ch).flatten()?;
    let result=loop{
        let (_,mw,h,bl)=measure_leaf_cached(ctx.tree,ch,src.as_ref(),q.env,known,cold.leaf_memos)?;
        let d=reuse(&[39,known[0].is_some() as u32,opt(known[0]),known[1].is_some() as u32,opt(known[1]),x[0],x[1],y[0],y[1],w(mw),w(h)]);
        if d[0]==0{break reuse(&[40,d[1],d[3],w(e[0]),w(e[1]),bl.is_some() as u32,opt(bl),w(pad.top),w(b.top),y[2]])}
        known=[Some(u(d[1])),(d[2]!=0).then_some(u(d[3]))];
    };
    let baseline=(result[2]!=0).then_some(u(result[3]));
    Some(ctx.arena.insert_leaf_in_space(q,i.deps,i.hints,i.epoch,ch,size(&result),pad,s.border,
        Baselines{first:baseline,last:baseline},None,proof(result[4])))
}
fn child_empty(ch:NodeKey,i:&NodeInfo<'_>,q:&ConstraintSpace,ctx:&StepContext<'_>)->Option<FragmentId>{
    let m=Metrics::new(i.style,q,ctx.tree.calc_table()).ok()?;
    let size=LayoutSize{width:m.used(0,Z),height:m.used(1,Z)};
    let d=reuse(&[41,q.new_formatting_context as u32,m.empty() as u32,w(q.margin_strut.positive),w(q.margin_strut.negative),
        q.bfc_offset.is_some() as u32,opt(q.bfc_offset.map(|p|p.y)),m.size[1].is_some() as u32,opt(m.size[1]),w(size.height),m.definite[1] as u32]);
    Some(publish(ctx,i,q,None,Fragment{node:ch,size,padding:m.padding,border:i.style.border,
        overflow:LayoutRect{width:size.width,height:size.height,..Default::default()},self_collapsing:d[0]!=0,
        end_margin_strut:pair(&d[1..]),bfc_block_offset:Some(u(d[3])),proof:proof(d[4]),provisional:ctx.provisional,..Default::default()}))
}
struct Loan{
    id:FragmentId,space:SpaceId,size:LayoutSize,overflow:LayoutRect,bl:Baselines,
    sc:bool,end:MarginStrut,off:Option<U>,run:Option<u64>,previous:bool
}
fn solve(ch:NodeKey,i:&NodeInfo<'_>,q:&ConstraintSpace,slot:usize,mode:u32,list:&ChildList,ctx:&StepContext<'_>,
         cold:&mut ColdContext<'_>,budget:&mut Budget,depth:u8,a:Allow)->Option<Loan>{
    let solver=child_solver_for(i.style);
    let prior=cold.prev;
    let services=reuse(&[51,0,0,0,prior.is_some() as u32,cold.has_patched(ch) as u32,mode]);
    let prev=if services[1]!=0{
        ctx.arena.reuse_child_if_matches(prior?,slot,ch,i.epoch,q,i.deps,i.hints)
    }else{None};
    let cached=prev.or_else(||cold.lookup_cached(ctx.arena,ch,solver,q,i.deps,i.hints,i.epoch));
    let mut r=[30,prev.is_some() as u32,cached.is_some() as u32,(mode==2) as u32,0,i.children.len() as u32,
        i.style.display as u32,cold.is_declined(ch) as u32,depth as u32,i.has_leaf as u32];
    let mut d=reuse(&r);
    if d[0]==0{
        r[4]=if mode==0 && services[8]!=0{1}else{simple_child_ok(ctx.tree,ch,i,depth,a) as u32};
        d=reuse(&r)
    }
    let old=||match mode{
        1=>list.get(slot).and_then(|p|ctx.arena.with(p.fragment,|f|(f.node==ch).then_some(p.fragment))),
        _=>prior.and_then(|pf|ctx.arena.prev_child_at(pf,slot,ch)).map(|v|v.0)
    };
    let id=match d[0]{
        1|2=>cached?,
        3=>{
            let saved=core::mem::replace(&mut cold.prev,old());
            let result=inner(ch,q,None,ctx,cold,budget,d[1] as u8);
            cold.prev=saved;
            let transient=cold.take_transient_decline();
            match reuse(&[31,result.is_some() as u32,transient as u32,d[1],
                (q.available[0]==Available::MinContent) as u32,(q.available[1]==Available::MinContent) as u32])[0]{
                1=>cold.mark_declined(ch),2=>cold.mark_transient_decline(),_=>{}
            }
            result?
        },
        4=>{
            let child=StepContext{tree:ctx.tree,arena:ctx.arena,node:ch,prior:None,key:None,child:None,child_proof:None,
                provisional:ctx.provisional,shaping:&[],inline_cache:None};
            let k=QuestionKind::Layout(*q);
            match cold.try_answer(solver,&k,&child,old(),budget)?{Ok(FrameAnswer::Layout(id))=>id,_=>return None}
        },
        5=>child_measure(ch,i,q,ctx,cold)?,
        6=>child_empty(ch,i,q,ctx)?,
        _=>return None
    };
    let (mut item,n)=ctx.arena.with(id,|f|(Loan{id,space:f.key.0,size:f.size,overflow:f.overflow_for_parent(i.style),bl:f.baselines,
        sc:f.self_collapsing,end:f.end_margin_strut,off:f.bfc_block_offset,run:None,previous:prev.is_some()},f.out_of_flow.len()));
    let serial=cold.last_serial();
    match reuse(&[53,n as u32,d[0],cold.recording_obs() as u32,serial as u32,(serial>>32) as u32])[0]{
        0=>{ctx.arena.release(id);return None},
        2=>item.run=Some(serial),
        3=>item.run=Some(cold.alloc_serial()),
        _=>{}
    }
    Some(item)
}
fn observe(cold:&mut ColdContext<'_>,node:NodeKey,run:u64,ch:NodeKey,s:&BoxStyle,f:&Loan){
    cold.record_obs(ColdObs{parent:node,parent_solver:Solver::Block,parent_run:run,child:ch,child_solver:child_solver_for(s),
        child_run:f.run,fragment:f.id,space:f.space,ineligible:false,measure_unconstrained_block:false,intrinsic_sizes:None});
}
fn retain(ctx:&StepContext<'_>,cold:&mut ColdContext<'_>,node:NodeKey,run:u64,keep:bool,ch:NodeKey,s:&BoxStyle,
          f:&Loan,offset:LayoutPoint,list:&mut ChildList,patching:bool,slot:usize){
    let item=PlacedChild{offset,fragment:f.id};
    let d=reuse(&[32,cold.recording_obs() as u32,keep as u32,f.previous as u32,patching as u32,(list.get(slot)==Some(&item)) as u32]);
    if d[0]!=0{observe(cold,node,run,ch,s,f)}
    match d[1]{
        1=>list.push_retained(ctx.arena,item),
        2=>{list.replace(ctx.arena,slot,item);ctx.arena.release(f.id)},
        3=>ctx.arena.release(f.id),_=>unreachable!()
    }
}

fn absolute(ch:NodeKey,i:&NodeInfo<'_>,cb:LayoutRect,p:&ConstraintSpace,slot:usize,list:&ChildList,
        ctx:&StepContext<'_>,cold:&mut ColdContext<'_>,b:&mut Budget,depth:u8,a:Allow)->Option<(Loan,LayoutPoint)>{
    let s=i.style;
    let mut input=info(43,i,depth,a);
    input[30]=w(s.gutter_extent(0));input[31]=w(s.gutter_extent(1));
    if !yes(&input){return None}
    let calc=ctx.tree.calc_table();
    let basis=[Some(cb.width),Some(cb.height)];
    let [x,y]=basis;
    let [top,right,bottom,left]=resolve_lengths(s.inset,[y,x,y,x],calc).ok()?;
    let m=sides(s.margin,x,calc).ok()?;
    let e=edges(sides(s.padding,x,calc).ok()?,s.border);
    let mut q=ConstraintSpace{percent_basis:basis,new_formatting_context:true,env:p.env,..Default::default()};
    let mut inputs=[[0;16];2];
    for (axis,(lo,hi,length,start,end)) in [(left,right,cb.width,m.left,m.right),(top,bottom,cb.height,m.top,m.bottom)].into_iter().enumerate(){
        let mut r=[44,axis as u32,(s.size[axis]==LengthValue::Auto) as u32,lo.is_some() as u32,opt(lo),
            hi.is_some() as u32,opt(hi),w(length),w(start),w(end),w(e[axis]),s.box_sizing as u32,0,0,0,0];
        let mut d=reuse(&r);
        match d[0]{
            0=>return None,
            2=>{
                let min=resolve_length(s.min_size[axis],basis[axis],calc).ok()?;
                let max=resolve_length(s.max_size[axis],basis[axis],calc).ok()?;
                r[12..].copy_from_slice(&[min.is_some() as u32,opt(min),max.is_some() as u32,opt(max)]);
                d=reuse(&r);q.fixed[axis]=Some((u(d[2]),Definite(true)))
            },
            _=>{}
        }
        q.available[axis]=Available::Definite(u(d[1]));
        inputs[axis]=r;
    }
    let f=solve(ch,i,&q,slot,2,list,ctx,cold,b,depth,a)?;
    let mut coords=[0;2];
    for (axis,(start,dim)) in [(cb.x,f.size.width),(cb.y,f.size.height)].into_iter().enumerate(){
        let r=inputs[axis];let d=reuse(&[45,r[3],r[4],r[5],r[6],w(start),r[7],w(dim),r[8],r[9]]);
        if d[0]==0{ctx.arena.release(f.id);return None}
        coords[axis]=d[1]
    }
    Some((f,pt(&coords)))
}
fn walk(kids:&[NodeKey],t:&dyn LayoutTree,v:&mut Reply,place:bool)->Option<(NodeKey,usize)>{
    loop{
        let next=kids.get(v[1] as usize).copied();
        let s=next.map(|k|t.style(k));
        *v=reuse(&[14,v[1],kids.len() as u32,s.map_or(0,|x|x.display as u32),s.map_or(0,|x|x.position as u32),v[2],v[3],place as u32]);
        match v[0]{0=>return None,3=>return Some((next?,v[4] as usize)),_=>{}}
    }
}
pub(crate) fn try_answer_cold_block(k:&QuestionKind,ctx:&StepContext<'_>,cold:&mut ColdContext<'_>,b:&mut Budget)->Option<Result<FrameAnswer,LayoutRefusal>>{
    let builtin=if ctx.provisional.is_none(){cold.has_builtin(Solver::Block)}else{false};
    if !yes(&[10,ctx.provisional.is_some() as u32,builtin as u32,cold.is_declined(ctx.node) as u32,kind(k)]){return None}
    let (QuestionKind::Layout(sp)|QuestionKind::Measure(sp))=k else{unreachable!()};
    Some(Ok(FrameAnswer::Layout(inner(ctx.node,sp,ctx.key,ctx,cold,b,0)?)))
}
fn inner(node:NodeKey,p:&ConstraintSpace,key:Option<(SpaceId,Epoch)>,ctx:&StepContext<'_>,cold:&mut ColdContext<'_>,b:&mut Budget,depth:u8)->Option<FragmentId>{
    let prev=cold.prev;
    match reuse(&pre_row(prev.is_some(),b,depth,p))[0]{0=>return None,2=>{cold.mark_transient_decline();return None},_=>{}}
    let t=ctx.tree;
    let i=t.node_info(node);let s=i.style;let kids=i.children;let calc=t.calc_table();
    if !yes(&parent_row(&i,p,t.text_style(node).properties.is_some())){return None}
    let a=[cold.has_builtin(Solver::Flex),cold.has_builtin(Solver::Grid),cold.has_builtin_leaf()];
    if yes(&[50,prev.is_some() as u32,kids.len() as u32]){
        let mark=cold.obs_mark();
        let answer=patch::patch(node,p,key,&i,prev?,ctx,cold,b,depth,a);
        if reuse(&[50,0,0,0,0,1,answer.is_some() as u32])[2]!=0{cold.truncate_obs(mark)}else{return answer}
    }
    if reuse(&[13,kids.len() as u32,b.remaining])[1]==0{cold.mark_transient_decline();return None}
    let mut v=[0;16];
    while let Some((ch,_))=walk(kids,t,&mut v,false){
        let c=t.node_info(ch);
        let simple=simple_child_ok(t,ch,&c,depth,a);
        if reuse(&[51,0,0,0,prev.is_some() as u32,0,0,simple as u32,yes(&info(6,&c,depth,a)) as u32])[2]==0{return None}
    }
    let mode=reuse(&[15,v[3],v[2],s.position as u32])[0];
    if mode==0{return None}
    let m=Metrics::new(s,p,calc).ok()?;
    let sep=separated(t,node,p,s);
    let init=reuse(&[33,w(p.margin_strut.positive),w(p.margin_strut.negative),sep as u32,w(m.start.y),
        m.size[0].is_some() as u32,m.grows[0] as u32,m.inner(0).is_some() as u32,m.inner(1).is_some() as u32,m.definite[1] as u32]);
    let mut placed_size=LayoutSize::default();
    let mut ov=LayoutRect::default();
    let (count,cb,basis)=if mode==2{
        let h=m.size[1].unwrap_or_else(||m.clamp(1,m.edges[1]));
        let d=reuse(&[42,depth as u32,sep as u32,m.size[0].is_some() as u32,m.grows[0] as u32,p.new_formatting_context as u32,
            m.size[1].is_some() as u32,w(m.min[1]),w(m.edges[1]),w(s.border.left),w(s.border.top),opt(m.size[0]),w(s.border.right),w(h),w(s.border.bottom)]);
        if d[0]==0{return None}
        placed_size=LayoutSize{width:m.size[0]?,height:h};ov.width=placed_size.width;ov.height=h;
        let cb=rect(&d[1..]);
        (v[3],cb,[Some(cb.width),Some(cb.height)])
    }else{
        if init[6]==0{return None}
        (v[2],Default::default(),[m.inner(0),if init[7]!=0{m.inner(1)}else{None}])
    };
    let rec=cold.recording_obs();
    let mark=cold.obs_mark();
    let prior=cold.prev_serial(node);
    let eligibility=container(&m,s,p,sep);
    let state=if let Some(pf)=prev{
        ctx.arena.with(pf,|f|reuse(&[29,1,node.index,f.node.index,node.generation,f.node.generation,count,f.children.len() as u32,rec as u32,
            f.out_of_flow.len() as u32,(f.provisional==ctx.provisional) as u32,
            (ctx.arena.space(f.key.0)==p.normalize_for(i.deps,i.hints)) as u32,prior.is_some() as u32,eligibility as u32]))
    }else{reuse(&[29,0,0,0,0,0,count,0,rec as u32,0,0,0,0,eligibility as u32])};
    let serial=match state[1]{0=>0,1=>cold.alloc_serial(),_=>prior?};
    let mut bookmark=state[2]!=0;
    let mut list=if state[0]!=0{ctx.arena.with(prev?,|f|f.children.clone())}else{ChildList::with_hint(count as usize)};
    let mut cursor=wide(&init[4..]);let mut adjoins=init[1]!=0;let mut pending=pair(&init[2..]);
    let mut leading=p.margin_strut;let mut resolved=init[0];let mut has=false;let mut bl=Baselines::default();
    v=[0;16];
    while let Some((ch,slot))=walk(kids,t,&mut v,true){
        let ci=t.node_info(ch);let cs=ci.style;
        if mode==2{
            let Some((f,offset))=absolute(ch,&ci,cb,p,slot,&list,ctx,cold,b,depth,a) else{cold.truncate_obs(mark);return None};
            retain(ctx,cold,node,serial,state[1]==2,ch,cs,&f,offset,&mut list,state[0]!=0,slot);
            include(&mut ov,f.overflow,offset);continue
        }
        let margins=block_margins(cs,basis[0],calc).ok()?;
        let offer=child_offer(margins,cursor,pending,basis[0]?,cs,ci.has_leaf);
        let q=make_offer(&ci,&offer,basis,p,t)?;
        let Some(f)=solve(ch,&ci,&q,slot,0,&list,ctx,cold,b,depth,a) else{cold.truncate_obs(mark);return None};
        let off=reuse(&offset_row(m.start.x,margins,u(offer[2]),pair(&offer),q.new_formatting_context,f.off,adjoins));
        let mut offset=pt(&off);
        if reuse(&[51,0,0,0,0,0,0,0,0,cs.position as u32,(cs.inset==[LengthValue::Auto;4]) as u32])[3]!=0{
            let Ok(shift)=relative_offset(cs.inset,basis,Writing::default(),calc) else{ctx.arena.release(f.id);cold.truncate_obs(mark);return None};
            offset=translate(offset,shift)
        }
        if bookmark{
            let ok=ctx.arena.with(f.id,|frag|child_placed_ok(frag,cs,margins,u(off[0]),u(opt(basis[0])),m.start.x));
            bookmark=reuse(&[32,0,0,0,0,0,0,0,0,0,1,child_style_ok(cs) as u32,ok as u32])[3]!=0;
        }
        retain(ctx,cold,node,serial,state[1]==2,ch,cs,&f,offset,&mut list,state[0]!=0,slot);
        include(&mut ov,f.overflow,offset);
        let last=super::alignment_baseline(cs.display,f.bl);
        let fold=reuse(&[34,w(offset.y),bl.first.is_some() as u32,opt(bl.first),f.bl.first.is_some() as u32,opt(f.bl.first),
            bl.last.is_some() as u32,opt(bl.last),last.is_some() as u32,opt(last),w(leading.positive),w(leading.negative),resolved,
            adjoins as u32,has as u32,f.sc as u32,offer[0],offer[1],w(f.end.positive),w(f.end.negative),w(margins.bottom),off[2]]);
        bl=Baselines{first:(fold[0]!=0).then_some(u(fold[1])),last:(fold[2]!=0).then_some(u(fold[3]))};
        leading=pair(&fold[4..]);resolved=fold[6];adjoins=fold[7]!=0;has=fold[8]!=0;
        if fold[11]!=0{
            let adv=reuse(&advance_row(cursor,u(off[1]),u(offer[2]),f.size.height,f.end,margins.bottom,slot));
            cursor=wide(&adv);pending=pair(&adv[2..])
        }else{pending=pair(&fold[9..])}
    }
    if mode==1{
        let d=reuse(&[35,cursor.raw() as u32,(cursor.raw()>>32) as u32,w(pending.positive),w(pending.negative),sep as u32,
            m.can_collapse_end() as u32,adjoins as u32,w(m.start.y)]);
        placed_size=LayoutSize{width:m.used(0,Z),height:m.used(1,u(d[0]))};
        include(&mut ov,LayoutRect{width:placed_size.width,height:placed_size.height,..Default::default()},Default::default());
    }
    let d=reuse(&[36,sep as u32,has as u32,m.empty() as u32,w(leading.positive),w(leading.negative),w(pending.positive),w(pending.negative),
        m.can_collapse_end() as u32,w(m.min[1]),w(m.edges[1]),cursor.raw() as u32,(cursor.raw()>>32) as u32,resolved,
        p.bfc_offset.is_some() as u32,opt(p.bfc_offset.map(|x|x.y)),m.size[1].is_some() as u32,opt(m.size[1]),w(placed_size.height),m.definite[1] as u32]);
    b.charge(reuse(&[49,count])[0]);
    #[cfg(debug_assertions)]{b.layout_work.child_questions+=count}
    let id=publish(ctx,&i,p,key,Fragment{node,size:placed_size,children:list,padding:m.padding,border:s.border,baselines:bl,overflow:ov,
        bfc_block_offset:Some(u(d[3])),self_collapsing:d[0]!=0,end_margin_strut:pair(&d[1..]),proof:proof(d[4]),provisional:ctx.provisional,..Default::default()});
    if rec{cold.set_last_serial(serial);if bookmark{cold.record_bookmark(node,id,serial)}}
    Some(id)
}
