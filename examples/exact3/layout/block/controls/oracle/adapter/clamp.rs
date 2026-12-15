#[cfg(exact_core_no_std)]
use crate::no_std_prelude::*;
use crate::geometry::separate;
use alloc::rc::Rc;
use core::{cell::RefCell,num::{NonZeroU32,NonZeroU8}};
use exact_layout::*;
type MakeFrame=Rc<dyn Fn(&QuestionKind)->Box<dyn SolverFrame>>;

#[derive(Default)]
struct Store{slots:Vec<u64>,counts:[u32;2]}
impl Store{
    fn migrate(&mut self,new:&mut [u64])->bool{lb_native::lb_clamp_move(&self.slots,new,&mut self.counts).unwrap()}
    fn visit(&mut self,op:u32,n:NodeKey,v:u32)->Option<LayoutUnit>{
        loop{
            let status=lb_native::lb_clamp_change(&mut self.slots,&mut self.counts,op,n.index,n.generation,v).unwrap();
            match status>>32{
                0|2=>return None,
                1=>return Some(ct_unit(status as u32)),
                3=>{
                    let mut new=vec![0;status as u32 as usize];
                    assert!(self.migrate(&mut new));
                    self.slots=new
                }
                _=>panic!("invalid clamp storage")
            }
        }
    }
}
#[derive(Clone,Default)]
pub struct ClampSizes(Rc<RefCell<Store>>);
enum Pass{
    Natural,Searching(FragmentId,Box<Search>),
    Ellipsis{natural:FragmentId,end:LayoutUnit,room:LayoutUnit,search:Box<Search>},
    Clamped(Vec<NodeKey>)
}
pub struct ClampFrame{
    inner:Box<dyn SolverFrame>,kind:QuestionKind,lines:Option<NonZeroU32>,sizes:ClampSizes,make:MakeFrame,pass:Pass
}
struct Level{
    fragment:Rc<Fragment>,at:usize,child:usize,end:Option<LayoutUnit>,in_run:bool,past:bool,entered:LayoutUnit
}
impl Level{
    fn new(fragment:Rc<Fragment>)->Self{
        Self{fragment,at:0,child:0,end:None,in_run:false,past:false,entered:LayoutUnit::ZERO}
    }
}
struct Search{
    arena:FragmentArena,stack:Vec<Level>,remaining:i64,block_bounds:[LayoutUnit;2],sizes:Vec<(NodeKey,LayoutUnit)>,mixed_line:MixedLine
}
#[derive(Clone,Copy)]
enum MixedLine{Absent,LeadingImage(LayoutUnit),Unmeasured}
enum Found{Pending,Done(Option<LayoutUnit>)}

impl ClampFrame{
    pub fn new(kind:&QuestionKind,lines:Option<NonZeroU8>,sizes:ClampSizes,make:impl Fn(&QuestionKind)->Box<dyn SolverFrame>+'static)->Self{
        Self::with_line_limit(kind,lines.map(Into::into),sizes,make)
    }
    pub fn with_line_limit(kind:&QuestionKind,lines:Option<NonZeroU32>,sizes:ClampSizes,make:impl Fn(&QuestionKind)->Box<dyn SolverFrame>+'static)->Self{
        let d=clamp_call(&limit_row(kind,lines));
        Self{inner:make(kind),kind:kind.clone(),lines:NonZeroU32::new(d[0]),sizes,make:Rc::new(make),pass:Pass::Natural}
    }
    fn give_size(&self,q:&mut Question){
        let value=self.sizes.0.borrow_mut().visit(0,q.node,0);
        let d=clamp_call(&[12,ct_tag(&q.kind),value.is_some() as u32,ct_optional(value)]);
        if d[0]!=0{set_fixed(&mut q.kind,ct_unit(d[1]))}
    }
}
fn set_fixed(k:&mut QuestionKind,v:LayoutUnit){
    let (QuestionKind::Layout(p)|QuestionKind::Measure(p))=k else{unreachable!()};
    p.fixed[1]=Some((v,Definite(false)))
}
impl Search{
    fn read_lines(&mut self,ctx:&StepContext<'_>,budget:&mut Budget,limit:Option<LayoutUnit>)->bool{
        let l=self.stack.last_mut().unwrap();
        let id=l.fragment.lines;
        if clamp_call(&[22,id.is_some() as u32,budget.remaining,0])[0]==1{return true}
        ctx.arena.with_lines(id.unwrap(),|lines|{
            let mut left=0;
            loop{
                let batch=clamp_call(&[22,1,budget.remaining,left]);left=batch[1];
                match batch[0]{
                    0=>{budget.charge(1);return false}
                    1=>return true,
                    2=>{budget.charge(1);continue}
                    3=>{},_=>unreachable!()
                }
                let current=lines.get(l.at);
                let d=match current{
                    Some(line)=>clamp_call(&line_row(l,line,limit,self.remaining,self.mixed_line)),
                    None=>clamp_call(&[14])
                };
                if d[0]==0{return true}
                l.at=d[1] as usize;l.in_run=d[2]!=0;l.past=d[3]!=0;
                self.remaining=(d[4] as u64|((d[5] as u64)<<32)) as i64;
                l.end=(d[6]!=0).then_some(ct_unit(d[7]));
                self.mixed_line=match d[8]{
                    0=>MixedLine::Absent,1=>self.mixed_line,2=>MixedLine::Unmeasured,
                    3=>{
                        let line=current.unwrap();
                        let v=clamp_call(&image_row(ctx,&l.fragment,line));
                        if v[0]!=0{MixedLine::LeadingImage(ct_unit(v[1]))}else{MixedLine::Unmeasured}
                    }
                    _=>unreachable!()
                };
            }
        })
    }
    fn step(&mut self,ctx:&StepContext<'_>,budget:&mut Budget)->Result<Found,LayoutRefusal>{
        loop{
            let l=self.stack.last().unwrap();
            let child=l.fragment.children.get(l.child).copied();
            let inner=child.map(|c|ctx.arena.get(c.fragment));
            let s=inner.as_ref().map(|f|ctx.tree.style(f.node));
            let mut row=[13,child.is_some() as u32,s.is_some_and(separate) as u32,s.map_or(0,|s|s.display as u32),0,
                l.past as u32,budget.remaining,l.child as u32];
            let mut d=clamp_call(&row);
            if d[0]==2{
                row[4]=if self.read_lines(ctx,budget,child.map(|v|v.offset.y)){1}else{2};
                row[5]=self.stack.last().unwrap().past as u32;
                row[6]=budget.remaining;d=clamp_call(&row)
            }
            match d[0]{
                0=>{if row[4]==1{budget.charge(1);}return Ok(Found::Pending)}
                1=>self.stack.last_mut().unwrap().child=d[1] as usize,
                3=>return Err(LayoutRefusal::UnlinkedSolver("line-clamp-anonymous-block")),
                4=>{
                    budget.charge(1);
                    let top=self.stack.last_mut().unwrap();
                    top.in_run=false;top.child=d[1] as usize;top.entered=child.unwrap().offset.y;
                    self.stack.push(Level::new(inner.unwrap()))
                }
                5=>{
                    let done=self.stack.pop().unwrap();
                    let close=clamp_call(&close_row(ctx.tree,&done,&self.stack));
                    match close[0]{
                        0=>{},1=>return Ok(Found::Done(done.end)),
                        2=>return Err(LayoutRefusal::UnlinkedSolver("line-clamp-nested-path")),
                        3=>return Err(LayoutRefusal::UnlinkedSolver("line-clamp-path-limits")),
                        4=>{self.sizes.push((done.fragment.node,ct_unit(close[1])));self.stack.last_mut().unwrap().end=Some(ct_unit(close[2]));},
                        _=>unreachable!()
                    }
                }
                _=>unreachable!()
            }
        }
    }
}
impl SolverFrame for ClampFrame{
    fn step(&mut self,ctx:&mut StepContext<'_>,budget:&mut Budget)->FrameStep{
        let tag=pass_tag(&self.pass);
        match clamp_call(&[18,tag])[0]{
            2=>{
                let Pass::Ellipsis{natural,end,room,search}=core::mem::replace(&mut self.pass,Pass::Natural) else{unreachable!()};
                if clamp_call(&glyph_row(ctx,room))[0]!=0{return self.apply_size(ctx,natural,end,search)}
                return refuse_atomic(ctx,natural)
            }
            1=>{
                let Pass::Searching(_,s)=&mut self.pass else{unreachable!()};
                let outcome=s.step(ctx,budget);
                let reply=match outcome{Ok(Found::Pending)=>0,Ok(Found::Done(_))=>1,Err(_)=>2};
                let d=clamp_call(&[18,tag,2,reply]);
                if d[0]==7{return FrameStep::Continue}
                let Pass::Searching(id,s)=core::mem::replace(&mut self.pass,Pass::Natural) else{unreachable!()};
                return match (d[0],outcome){
                    (8,Ok(Found::Done(end)))=>self.clamp(ctx,id,end,s),
                    (9,Err(e))=>{ctx.arena.release(id);FrameStep::Refuse(e)}
                    _=>unreachable!()
                }
            }
            0=>{},_=>unreachable!()
        }
        let mut step=self.inner.step(ctx,budget);
        if let FrameStep::Ask(q)=&mut step{self.give_size(q);return step}
        let FrameStep::Finish(FrameAnswer::Layout(id))=step else{return step};
        let mut row=[18,tag,1,self.lines.map_or(0,NonZeroU32::get),0];
        if clamp_call(&row)[0]==3{self.forget();return step}
        let metrics=crate::geometry::Metrics::new(ctx.tree.style(ctx.node),ct_space(&self.kind).unwrap(),ctx.tree.calc_table());
        row[4]=match &metrics{Ok(m) if m.size[1].is_some()=>1,Err(_)=>2,_=>3};
        match clamp_call(&row)[0]{
            3=>step,
            5=>{ctx.arena.release(id);FrameStep::Refuse(LayoutRefusal::InvalidLength(metrics.err().unwrap()))},
            6=>{
                let search=Search{arena:ctx.arena.clone(),stack:vec![Level::new(ctx.arena.get(id))],remaining:i64::from(row[3]),
                    block_bounds:metrics.ok().unwrap().block_bounds(),sizes:Vec::new(),mixed_line:MixedLine::Absent};
                self.pass=Pass::Searching(id,Box::new(search));
                FrameStep::Continue
            },
            _=>unreachable!()
        }
    }
}
fn refuse_atomic(ctx:&StepContext<'_>,id:FragmentId)->FrameStep{
    ctx.arena.release(id);
    FrameStep::Refuse(LayoutRefusal::UnlinkedSolver("line-clamp-atomic-line"))
}
impl ClampFrame{
    fn clamp(&mut self,ctx:&StepContext<'_>,id:FragmentId,end:Option<LayoutUnit>,search:Box<Search>)->FrameStep{
        let row=finish_row(&self.kind,end,&search,ctx.tree.epoch(ctx.node).0);
        let d=clamp_call(&row);
        match d[0]{
            0=>FrameStep::Finish(FrameAnswer::Layout(id)),
            1=>self.apply_size(ctx,id,end.unwrap(),search),
            2=>{
                let revision=d[1] as u64|((d[2] as u64)<<32);
                let mark=exact_text::shaping::block_ellipsis(ctx.tree.text_style(ctx.node),revision);
                self.pass=Pass::Ellipsis{natural:id,end:end.unwrap(),room:ct_unit(row[6]),search};
                FrameStep::Shape(vec![(ctx.node,mark)])
            },
            3=>refuse_atomic(ctx,id),_=>unreachable!()
        }
    }
    fn apply_size(&mut self,ctx:&StepContext<'_>,id:FragmentId,end:LayoutUnit,search:Box<Search>)->FrameStep{
        let d=clamp_call(&apply_row(&ctx.arena.get(id),end,search.block_bounds));
        let mut k=self.kind.clone();set_fixed(&mut k,ct_unit(d[0]));ctx.arena.release(id);
        let mut keys=Vec::with_capacity(search.sizes.len());
        {
            let mut store=self.sizes.0.borrow_mut();
            for (n,v) in search.sizes{store.visit(1,n,ct_raw(v));keys.push(n)}
        }
        self.pass=Pass::Clamped(keys);
        self.inner=(self.make)(&k);
        FrameStep::Continue
    }
    fn forget(&mut self){
        let p=core::mem::replace(&mut self.pass,Pass::Natural);
        match (clamp_call(&[21,pass_tag(&p)])[0],p){
            (0,Pass::Natural)=>{},
            (1,Pass::Searching(id,s))|(1,Pass::Ellipsis{natural:id,search:s,..})=>s.arena.release(id),
            (2,Pass::Clamped(keys))=>{
                let mut store=self.sizes.0.borrow_mut();
                for n in keys{store.visit(2,n,0);}
            }
            _=>unreachable!()
        }
    }
}
impl Drop for ClampFrame{fn drop(&mut self){self.forget()}}
