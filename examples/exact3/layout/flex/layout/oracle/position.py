from pathlib import Path
from geo import wrap
from advance import change
BASE=Path(__file__).resolve().parent

def trace(src):
    p=src/"layout/cold.rs"
    body=p.read_text()
    body=wrap(body,"position",0,"let d=self.static_input(node,ctx,parent);","""
let e=self.extras().pending_oof.back().copied().unwrap();let r=e.static_rect.unwrap();
save_pos(55,&d,&[self.i as u32,e.static_position.x.raw() as u32,e.static_position.y.raw() as u32,r.size.width.raw() as u32,r.size.height.raw() as u32,r.align[0] as u32,r.align[1] as u32]);""")
    body=wrap(body,"forward_descendant",0,"let (d,_)=self.forward_input(ctx);","""
let mut r=[0;11];r[0]=self.descendants as u32;r[1]=answer as u32;
if answer{
 let e=self.extras().pending_oof.back().copied().unwrap();
 r[2]=e.static_position.x.raw() as u32;r[3]=e.static_position.y.raw() as u32;
 if let Some(cb)=e.containing_block{r[4]=1;r[5..9].copy_from_slice(&position_box(cb.padding_box));r[9]=cb.writing.mode as u32;r[10]=cb.writing.direction as u32;}
}
save_pos(56,&d,&r);""")
    body=change(body,"if self.extras.as_deref().is_none_or(|e| e.position.is_none()) {","let queue=self.queue_input();if self.extras.as_deref().is_none_or(|e| e.position.is_none()) {")
    body=change(body,"                self.phase = Phase::Finish;\n                return None;", "                self.phase = Phase::Finish;save_pos(59,&queue,&[phase_tag(&self.phase)]);\n                return None;")
    body=change(body,"let child = ctx.tree.style(entry.node);","save_pos(59,&queue,&[1]);let child = ctx.tree.style(entry.node);let d=self.container_input(parent,entry,child);")
    body=change(body,"self.extras().oof.push(entry);","self.extras().oof.push(entry);save_pos(57,&d,&[1]);")
    body=change(body,"match PositionedBox::new_with_clearance(","""let mut r=[0;9];r[1..5].copy_from_slice(&position_box(cb.padding_box));r[5..9].copy_from_slice(&position_sides(eff_cl));save_pos(57,&d,&r);
            match PositionedBox::new_with_clearance(""")
    body=change(body,"        }\n        match self.extras().position.as_mut()", "        }else{save_pos(59,&queue,&[0]);}\n        match self.extras().position.as_mut()")
    body=change(body,"self.extras().position = None;","let d=self.position_fragment(ctx,parent,id,offset);self.extras().position = None;")
    body=change(body,"self.phase = Phase::PositionedDescendants;\n                }", """self.phase = Phase::PositionedDescendants;
                }
let mut r=[0;11];r[0]=phase_tag(&self.phase);r[1]=self.descendants as u32;
for(j,v) in self.bounds.fx_bounds().into_iter().enumerate(){write_long(&mut r,2+2*j,v);}
r[10]=1;save_pos(58,&d,&r);""")
    p.write_text(body.replace("pub(crate) fn ","pub(super) fn ")+"\n"+(BASE/"adapter/position_wire.rs").read_text()+"""
fn save_pos(op:u64,d:&[u32],r:&[u32]){
 if !cfg!(target_arch="wasm32"){
 let mut row=vec![op,98,11];row.extend(d.iter().chain(r).map(|&x|x as u64));row.resize(112,0);
 crate::trace::save(&row);
 }
}
""")

def adapt(src,replace):
    p=src/"layout/cold.rs"
    body=replace(p.read_text().replace("pub(super) fn ","pub(crate) fn "),"position","""
let q=pos(55,&self.static_input(node,ctx,parent));
let entry=OutOfFlow{node,static_writing:self.c.writing,static_position:LayoutPoint{x:u(q[1]),y:u(q[2])},
 static_rect:Some(StaticPositionRect{size:LayoutSize{width:u(q[3]),height:u(q[4])},align:[static_align(q[5]),static_align(q[6])]}),containing_block:None};
self.extras().pending_oof.push_back(entry);
self.i=q[0] as usize;
""")
    body=replace(body,"forward_descendant","""
let(d,entry)=self.forward_input(ctx);
let q=pos(56,&d);
self.descendants=q[0] as usize;
if q[1]==0{return false;}
let mut e=entry.unwrap();
e.static_position=LayoutPoint{x:u(q[2]),y:u(q[3])};
if q[4]!=0{
 let mode=[WritingMode::HorizontalTb,WritingMode::VerticalRl,WritingMode::VerticalLr,WritingMode::SidewaysRl,WritingMode::SidewaysLr][q[9] as usize];
 let direction=[Direction::Ltr,Direction::Rtl][q[10] as usize];
 e.containing_block=Some(PositioningContainer{padding_box:position_rect(&q[5..]),writing:Writing{mode,direction}});
}
self.extras().pending_oof.push_back(e);
true
""")
    body=replace(body,"resolve_positioned","""
match pos(59,&self.queue_input())[0]{
 23=>{self.phase=Phase::Finish;return None;},
 1=>{
 let entry=self.extras().pending_oof.pop_front().unwrap();
 let s=ctx.tree.style(entry.node);
 let q=pos(57,&self.container_input(parent,entry,s));
 if q[0]!=0{self.extras().oof.push(entry);return None;}
 let cb=PositioningContainer{padding_box:position_rect(&q[1..]),writing:self.c.writing};
 let cl=LayoutSides{top:u(q[5]),right:u(q[6]),bottom:u(q[7]),left:u(q[8])};
 match PositionedBox::new_with_clearance(entry,solver(s),cb,cl,self.space.env,ctx.tree){
   Ok(v)=>self.extras().position=Some(Box::new(v)),Err(e)=>return Some(e.into())
 }
 },
 0=>(),
 _=>unreachable!()
}
match self.extras().position.as_mut().unwrap().step(ctx){
 PositionedStep::Ask(question)=>Some(FrameStep::Ask(question)),
 PositionedStep::Place(id,offset)=>{
   self.extras().position=None;
   let q=pos(58,&self.position_fragment(ctx,parent,id,offset));
   self.bounds.fx_update(core::array::from_fn(|j|read_long(&q,2+2*j)),q[10]);
   self.placed.push(ctx.arena,PlacedChild{fragment:id,offset});
   self.phase=next_phase(q[0]);self.descendants=q[1] as usize;
   None
 }
}
""")
    p.write_text(body.replace("pub(crate) fn ","pub(super) fn ")+"\n"+(BASE/"adapter/position_wire.rs").read_text()+"""
fn pos(op:u32,d:&[u32])->[u32;11]{
 let mut q=[0;11];flex_k::fx_layout_position(op,d,&mut q).unwrap();q
}
fn static_align(tag:u32)->StaticAlignment{
 match tag{0=>StaticAlignment::Near,1=>StaticAlignment::Far,7=>StaticAlignment::SpaceCenter,8=>StaticAlignment::SpaceEnd,_=>unreachable!()}
}
fn position_rect(d:&[u32])->LayoutRect{LayoutRect{x:u(d[0]),y:u(d[1]),width:u(d[2]),height:u(d[3])}}
""")
