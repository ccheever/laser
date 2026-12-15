from pathlib import Path
from geo import wrap
BASE=Path(__file__).resolve().parent

def views(src):
    p=src/"item.rs"
    p.write_text(p.read_text().replace("\nfn keyword_bits(", "\npub(crate) fn keyword_bits("))
    p=src/"geometry.rs"
    p.write_text(p.read_text().replace("\nfn container_words(","\npub(crate) fn container_words("))

def trace(src):
    views(src)
    p=src/"layout.rs"
    body=p.read_text().replace("let admission = Admission::new(node", """before=Some(layout_input(node,s,&space,ctx,enable_fast,resume.is_some(),&children,&c));
        let admission = Admission::new(node""")
    body=wrap(body,"new_with_scratch",0,"let mut before=None;", """
if let Ok(v)=&answer{save_layout(7,&before.unwrap(),&start_answer(v,ctx.tree,node));}""")
    body=body.replace("if self.held_count != 0 {\n            let arena", "if self.held_count != 0 {\n            retired=true;let arena")
    body=body.replace("arena.release(old);","released=true;arena.release(old);",1)
    body=body.replace("let mut items = core::mem::take(&mut self.items);","taken=true;let mut items = core::mem::take(&mut self.items);",1)
    for op,name,expr,out,init in [
        (8,"first_phase","None,&[inline_size as u32,empty as u32,resume as u32]", "first_code(&answer)",""),
        (9,"wrap_limit","Some(&self.c),&availability(self.space.available[self.c.main])","[answer.is_some() as u32,raw(answer)]",""),
        (10,"used_inner","Some(&self.c),&[axis as u32,content.raw() as u32,self.ratio_block_floor as u32]","[answer.raw() as u32]",""),
        (11,"border_size",None,"[answer.width.raw() as u32,answer.height.raw() as u32]",""),
        (12,"inner","Some(&self.c),&[self.main.raw() as u32,self.cross.raw() as u32]","answer.map(|v|v.raw() as u32)",""),
        (13,"scroll_axes","Some(&self.c),&[self.c.writing.mode as u32]","[bits(answer)]",""),
        (14,"take_scratch","None,&[self.held_count as u32,self.items.capacity() as u32,self.targets.capacity() as u32]","[taken as u32,(taken&&answer.items.capacity() as u32==d[1]) as u32,(taken&&answer.targets.capacity() as u32==d[2]) as u32]","let mut taken=false;"),
        (15,"hold_final","None,&[self.held_count as u32,self.items[idx].final_id.is_some() as u32]","[self.held_count as u32,released as u32,self.items[idx].final_id.is_some() as u32]","let mut released=false;"),
        (16,"take_final","None,&[self.held_count as u32,self.items[idx].final_id.is_some() as u32]","[self.held_count as u32,answer.is_some() as u32]",""),
        (17,"drop","None,&[self.held_count as u32]","[retired as u32]","let mut retired=false;")
    ]:
        req="layout_args("+expr+")" if expr else "self.border_args()"
        body=wrap(body,name,0,init+"let d="+req+";",f"save_layout({op},&d,&{out});")
    p.write_text(body+"\n"+(BASE/"adapter/start_wire.rs").read_text()+"\n"+(BASE/"start_observe.rs").read_text())
    p=src/"simple_inline.rs"
    p.write_text(wrap(p.read_text(),"try_answer_simple_flex",0,"","""
if answer.is_some(){
 if let QuestionKind::Measure(space)|QuestionKind::Layout(space)=kind{
    let _=crate::layout::Layout::new_with_scratch(ctx.node,ctx.tree.style(ctx.node),space.clone(),ctx,true,None,BoxChildren::new(ctx.node),Default::default());
 }
}"""))


def adapt(src,replace):
    views(src)
    p=src/"layout.rs"
    body=p.read_text()
    first=body.index("    #[inline(never)]\n    fn can_skip_row_inline")
    body=body[:first]+body[body.index("    #[inline(never)]\n    pub fn new_with_scratch",first):]
    body=body.replace("const MAX_SCRATCH_CAP: usize = 64;","")
    start=body.index("        let intrinsic_ratio =")
    end=body.index("    #[inline]\n    fn extras",start)
    body=body[:start]+"""
let d=layout_input(node,s,&space,ctx,enable_fast,resume.is_some(),&children,&c);
let q=layout_call(7,&d);
Ok(Self {
    c,space,phase:layout_initial(&q),children,in_source_order:SourceOrder::default(),
    admission,fast:q[6]!=0,items:scratch.items,targets:scratch.targets,lines:SmallLines::default(),
    line:0,i:0,natural_main:ZERO,main:u(q[4]),cross:u(q[5]),ratio_block_floor:q[3]!=0,
    cross_sum:0,resolution:None,main_cursor:0,cross_cursor:0,line_offset:0,
    auto_index:0,descendants:0,placed:ChildList::with_hint(q[7] as usize),
    extras:None,held_count:0,arena:ctx.arena.clone(),bounds:ScrollContent::default(),
    baselines:Baselines::default(),first_aligned:false,last_aligned:false,proved:q[8]!=0,
    independent:q[2]!=0,sole_flex:None,flex_count:0,resume,
})
}
"""+body[end:]
    for name,code in {
        "first_phase":"layout_initial(&layout_call(8,&layout_args(None,&[inline_size as u32,empty as u32,resume as u32])))",
        "wrap_limit":"let q=layout_call(9,&layout_args(Some(&self.c),&availability(self.space.available[self.c.main])));(q[0]!=0).then(||u(q[1]))",
        "used_inner":"u(layout_call(10,&layout_args(Some(&self.c),&[axis as u32,content.raw() as u32,self.ratio_block_floor as u32]))[0])",
        "border_size":"let q=layout_call(11,&self.border_args());LayoutSize{width:u(q[0]),height:u(q[1])}",
        "inner":"let q=layout_call(12,&layout_args(Some(&self.c),&[self.main.raw() as u32,self.cross.raw() as u32]));[u(q[0]),u(q[1])]",
        "scroll_axes":"let m=layout_call(13,&layout_args(Some(&self.c),&[self.c.writing.mode as u32]))[0];[m&1!=0,m&2!=0]",
        "take_scratch":"""
let q=layout_call(14,&layout_args(None,&[self.held_count as u32,self.items.capacity() as u32,self.targets.capacity() as u32]));
if q[0]==0{return FlexScratch::default()}
let mut items=core::mem::take(&mut self.items);
let mut targets=core::mem::take(&mut self.targets);
if q[1]==0{items=Vec::new()}else{items.clear()}
if q[2]==0{targets=Targets::default()}else{targets.clear()}
FlexScratch{items,targets}""",
        "hold_final":"""
let slot=&mut self.items[idx].final_id;
let q=layout_call(15,&layout_args(None,&[self.held_count as u32,slot.is_some() as u32]));
self.held_count=q[0] as usize;
if q[1]!=0{arena.release(slot.take().unwrap());}
if q[2]!=0{arena.retain(id);*slot=Some(id);}""",
        "take_final":"""
let slot=&mut self.items[idx].final_id;
let q=layout_call(16,&layout_args(None,&[self.held_count as u32,slot.is_some() as u32]));
self.held_count=q[0] as usize;
if q[1]!=0{slot.take()}else{None}""",
        "drop":"""
let q=layout_call(17,&layout_args(None,&[self.held_count as u32]));
if q[0]!=0{
    let arena=self.arena.clone();
    let items=core::mem::take(&mut self.items);
    self.arena.retire_values(items.into_iter().filter_map(|v|v.final_id).map(move |id|arena.release(id)));
}""",
    }.items():
        body=replace(body,name,code)
    p.write_text(body+"\n"+(BASE/"adapter/start_wire.rs").read_text()+"\n"+(BASE/"adapter/start.rs").read_text())
