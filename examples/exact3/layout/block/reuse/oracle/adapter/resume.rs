pub(crate) fn reuse(input:&[u32])->Reply{
    let mut bytes=[0;160];
    for (b,x) in bytes.chunks_exact_mut(4).zip(input){b.copy_from_slice(&x.to_le_bytes())}
    let mut d=[0;16];
    assert!(lb_native::lb_reuse_call(&bytes,&mut d).unwrap());d
}
pub(crate) fn u(n:u32)->U{U::from_raw(n as i32)}
pub(crate) fn yes(input:&[u32])->bool{reuse(input)[0]!=0}
pub(crate) fn pair(d:&[u32])->MarginStrut{MarginStrut{positive:u(d[0]),negative:u(d[1])}}
pub(crate) fn pt(d:&[u32])->LayoutPoint{LayoutPoint{x:u(d[0]),y:u(d[1])}}
pub(crate) fn size(d:&[u32])->LayoutSize{LayoutSize{width:u(d[0]),height:u(d[1])}}
pub(crate) fn rect(d:&[u32])->LayoutRect{LayoutRect{x:u(d[0]),y:u(d[1]),width:u(d[2]),height:u(d[3])}}
pub(crate) fn wide(d:&[u32])->LayoutSum{LayoutSum::from_raw((d[0] as i64)|((d[1] as i64)<<32))}
pub(crate) fn plain_align(a:GridAlignment)->bool{yes(&[0,grid(a)])}
pub(crate) fn container(m:&Metrics,s:&BoxStyle,p:&ConstraintSpace,sep:bool)->bool{yes(&container_row(m,s,p,sep))}
pub(crate) fn child_style_ok(s:&BoxStyle)->bool{yes(&style_row(2,s))}
pub(crate) fn child_placed_ok(f:&Fragment,s:&BoxStyle,m:LayoutSides,x:U,width:U,left:U)->bool{yes(&placed_row(f,s,m,x,width,left))}
pub(crate) fn separated(tree:&dyn LayoutTree,node:NodeKey,sp:&ConstraintSpace,s:&BoxStyle)->bool{
    yes(&[28,tree.parent(node).is_none() as u32,sp.new_formatting_context as u32,separate(s) as u32])
}
fn probe(arena:&FragmentArena,tree:&dyn LayoutTree,kids:&[NodeKey],list:&ChildList,edge:bool,back:bool)->Option<Option<U>>{
    let mut step=0;
    loop{
        let d=reuse(&[17,list.len() as u32,kids.len() as u32,edge as u32,back as u32,step]);
        match d[0]{0=>return None,2|3=>return Some(None),_=>{}}
        step=d[2];
        let i=d[1] as usize;
        let p=list.get(i);
        let b=p.map(|v|arena.with(v.fragment,|f|f.baselines)).unwrap_or_default();
        let key=kids.get(i);
        let display=if back{key.map_or(0,|&k|tree.style(k).display as u32)}else{0};
        let v=reuse(&[16,p.is_some() as u32,key.is_some() as u32,edge as u32,b.first.is_some() as u32,opt(b.first),
            back as u32,display,b.last.is_some() as u32,opt(b.last),p.map_or(0,|v|w(v.offset.y))]);
        match v[0]{0=>return None,2=>return Some(Some(u(v[1]))),_=>{}}
    }
}
pub(crate) fn compute_baselines(arena:&FragmentArena,tree:&dyn LayoutTree,kids:&[NodeKey],list:&ChildList)->Option<Baselines>{
    Some(Baselines{first:probe(arena,tree,kids,list,false,false)?,last:probe(arena,tree,kids,list,false,true)?})
}
pub(crate) fn origin(arena:&FragmentArena,tree:&dyn LayoutTree,kids:&[NodeKey],list:&ChildList,m:&Metrics,d:&Reply)->Option<Reply>{
    if d[2]==0{return Some(reuse(&[18,0,w(m.start.y)]))}
    let i=d[3] as usize;
    let p=list.get(i)?;
    let s=tree.style(*kids.get(i)?);
    if !child_style_ok(s){return None}
    let a=block_margins(s,Some(m.inner(0)?),tree.calc_table()).ok()?;
    let v=arena.with(p.fragment,|f|reuse(&[18,1,w(m.start.y),f.self_collapsing as u32,w(a.top),w(a.bottom),
        w(f.end_margin_strut.positive),w(f.end_margin_strut.negative),w(p.offset.y),w(f.size.height)]));
    (v[4]!=0).then_some(v)
}
pub(crate) fn end_layout(ctx:&StepContext<'_>,kids:&[NodeKey],list:&ChildList,m:&Metrics,index:usize)->Option<(U,Baselines)>{
    let p=list.get(index)?;
    let a=block_margins(ctx.tree.style(kids[index]),Some(m.inner(0)?),ctx.tree.calc_table()).ok()?;
    let v=ctx.arena.with(p.fragment,|f|reuse(&finish_row(p.offset.y,f.size.height,f.end_margin_strut,a.bottom,m.start.y,f.self_collapsing)));
    if v[0]==0{return None}
    Some((m.used(1,u(v[1])),compute_baselines(ctx.arena,ctx.tree,kids,list)?))
}
pub(crate) fn child_offer(m:LayoutSides,base:LayoutSum,p:MarginStrut,width:U,s:&BoxStyle,leaf:bool)->Reply{
    reuse(&prep_row(p,m,base,width,separate(s),leaf))
}
pub(crate) fn question(d:&Reply,basis:[Option<U>;2],p:&ConstraintSpace)->ConstraintSpace{
    ConstraintSpace{available:[Available::Definite(u(d[3])),basis[1].map_or(Available::MaxContent,Available::Definite)],
        percent_basis:basis,new_formatting_context:d[4]!=0,env:p.env,margin_strut:pair(&d[6..]),..Default::default()}
}
pub(crate) fn route(mode:u32,ok:bool,same:bool,bfc:bool,incoming:MarginStrut,s:MarginStrut,
                  i:usize,old:U,new:U,budget:u32,len:usize)->u32{
    reuse(&[27,mode,ok as u32,same as u32,bfc as u32,w(incoming.positive),w(incoming.negative),w(s.positive),w(s.negative),
        i as u32,w(old),w(new),budget,len as u32])[0]
}
impl Resume{
    pub fn new(c:ChildResume<'_>,sp:&ConstraintSpace)->Option<Self>{
        let t=c.tree;
        let s=t.style(c.node);
        let m=Metrics::new(s,sp,t.calc_table()).ok()?;
        if !container(&m,s,sp,separated(t,c.node,sp,s)){return None}
        let kids=t.children(c.node);
        let d=reuse(&[23,c.first as u32,c.children.len() as u32,kids.len() as u32,c.end as u32]);
        match d[0]{
            0=>return None,
            2=>{probe(c.arena,t,kids,&c.children,true,false)?;probe(c.arena,t,kids,&c.children,true,true)?;},
            _=>{}
        }
        let v=origin(c.arena,t,kids,&c.children,&m,&d)?;
        Some(Self{list:c.children,index:c.first,end:d[1] as usize,same_len:d[0]==2,cursor:wide(&v),pending:pair(&v[2..]),asking:None})
    }
    fn finish_layout(&mut self,ctx:&StepContext<'_>,m:&Metrics)->ResumeStep{
        let kids=ctx.tree.children(ctx.node);
        let last=reuse(&[23,0,self.list.len() as u32,kids.len() as u32,0])[4];
        match end_layout(ctx,kids,&self.list,m,last as usize){
            None=>ResumeStep::Abort,Some((h,b))=>ResumeStep::Done(core::mem::take(&mut self.list),h,b)
        }
    }
    fn place(&mut self,ctx:&StepContext<'_>,metrics:&Metrics,id:FragmentId,ask:&AskingChild,mode:u32,old:Option<LayoutPoint>)->u32{
        let Some(width)=metrics.inner(0) else{return 0};
        let cs=ctx.tree.style(ask.node);
        let (ok,same,d,h,end,space)=ctx.arena.with(id,|f|{
            let d=reuse(&offset_row(metrics.start.x,ask.m,ask.base,ask.strut,ask.bfc,f.bfc_block_offset,false));
            (child_placed_ok(f,cs,ask.m,old.map_or(u(d[0]),|p|p.x),width,metrics.start.x),
                old.is_none()||f.node==ask.node,d,f.size.height,f.end_margin_strut,f.key.0)
        });
        let strut=match mode{2|3 if !ask.bfc=>ctx.arena.space(space).margin_strut,_=>ask.strut};
        let a=route(mode,ok,same,ask.bfc,strut,ask.strut,self.index,old.map_or(Z,|p|p.y),u(d[1]),0,self.list.len());
        let item=PlacedChild{fragment:id,offset:pt(&d)};
        match a{2=>self.list.replace(ctx.arena,self.index,item),3=>self.list.extend([(ctx.arena,item)]),_=>return a}
        let v=reuse(&advance_row(self.cursor,u(d[1]),ask.base,h,end,ask.m.bottom,self.index));
        self.cursor=wide(&v);self.pending=pair(&v[2..]);self.index=v[4] as usize;a
    }
}
impl Resuming for Resume{
    fn step(&mut self,ctx:&StepContext<'_>,m:&Metrics,sp:&ConstraintSpace)->ResumeStep{
        let kids=ctx.tree.children(ctx.node);
        let mode=reuse(&[24,self.index as u32,kids.len() as u32,self.end as u32,self.same_len as u32])[0];
        if mode==1{return self.finish_layout(ctx,m)}
        let node=kids[self.index];
        let cs=ctx.tree.style(node);
        if !child_style_ok(cs){return ResumeStep::Abort}
        let Some(width)=m.inner(0) else{return ResumeStep::Abort};
        let a=match block_margins(cs,Some(width),ctx.tree.calc_table()){Ok(v)=>v,Err(e)=>return ResumeStep::Error(e)};
        let d=child_offer(a,self.cursor,self.pending,width,cs,ctx.tree.has_measured_leaf(node));
        if d[5]==0{return ResumeStep::Abort}
        let ask=AskingChild{node,m:a,strut:pair(&d),base:u(d[2]),bfc:d[4]!=0};
        let prior=match mode{
            2=>{let Some(p)=self.list.get(self.index) else{return ResumeStep::Abort};Some((p.fragment,Some(p.offset)))},
            3=>ctx.previous_child(node).map(|id|(id,None)),
            _=>None
        };
        if let Some((id,old))=prior{
            match self.place(ctx,m,id,&ask,mode,old){
                0=>return ResumeStep::Abort,1=>return self.finish_layout(ctx,m),2|3=>return ResumeStep::Continue,_=>{}
            }
        }
        self.asking=Some(ask);
        ResumeStep::Ask(Question{node,solver:solver(cs),kind:QuestionKind::Layout(question(&d,[Some(width),None],sp))})
    }
    fn receive(&mut self,ctx:&StepContext<'_>,m:&Metrics,id:FragmentId)->ResumeStep{
        let Some(ask)=self.asking.take() else{return ResumeStep::Abort};
        match self.place(ctx,m,id,&ask,0,None){2|3=>ResumeStep::Continue,_=>ResumeStep::Abort}
    }
}
impl super::MeasuredBlockFrame{
    pub(crate) fn try_resume(&mut self,saved:&SavedChildren<'_>)->bool{
        #[cfg(debug_assertions)] let omitted=self.omitted.is_some();
        #[cfg(not(debug_assertions))] let omitted=false;
        if !yes(&[25,omitted as u32,(!matches!(self.kind,super::QuestionTag::Layout)) as u32]){return false}
        let Some(v)=saved.placements().and_then(|ctx|Resume::new(ctx,&self.space)) else{return false};
        self.extras().resume=Some(Box::new(v));true
    }
    pub(crate) fn step_resume(&mut self,ctx:&StepContext<'_>,answering:bool)->FrameStep{
        use super::Phase;
        let mut state=self.extras().resume.take().unwrap();
        let step=if answering{
            let FrameAnswer::Layout(id)=ctx.child.unwrap().expect("resumed block child answer") else{unreachable!()};
            state.receive(ctx,&self.metrics,id)
        }else{state.step(ctx,&self.metrics,&self.space)};
        let tag=match &step{ResumeStep::Abort=>0,ResumeStep::Continue=>1,ResumeStep::Ask(_)=>2,ResumeStep::Done(..)=>3,ResumeStep::Error(_)=>4};
        let d=reuse(&[26,tag,self.separate as u32,w(self.metrics.start.y),w(self.leading.positive),w(self.leading.negative)]);
        match (d[0],step){
            (1,_)=>{self.extras().resume=Some(state);self.phase=Phase::Resume},
            (2,ResumeStep::Ask(q))=>{self.extras().resume=Some(state);self.phase=Phase::ResumeAnswer;return FrameStep::Ask(q)},
            (4,ResumeStep::Error(e))=>return e.into(),
            (3,ResumeStep::Done(children,h,bl))=>{self.children=children;self.height=h;self.baselines=bl;self.phase=Phase::Publish},
            (0,_)=>{
                drop(state);
                self.children=ChildList::with_hint(ctx.tree.children(ctx.node).len());
                self.index=d[8] as usize;self.cursor=LayoutSum::from_raw(i64::from(u(d[4]).raw()));
                self.pending=pair(&d[6..]);self.baselines=Default::default();self.overflow=Default::default();
                self.phase=Phase::Children;
            },
            _=>unreachable!()
        }
        if matches!(d[0],0|3){self.has_content=d[1]!=0;self.measured=d[2]!=0;self.independent=d[3]!=0;self.adjoins=d[5]!=0}
        FrameStep::Continue
    }
}
