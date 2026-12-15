from pathlib import Path
from advance import change
BASE=Path(__file__).resolve().parent
def trace(src):
    p=src/"layout/cold.rs"
    body=p.read_text()
    body=change(body,"if let Some(renders) = self.children.scan_text(ctx.tree, ctx.node) {","""let scanned=self.children.scan_text(ctx.tree,ctx.node);let d=self.text_request(ctx,inline_size,scanned);if let Some(renders) = scanned {""")
    body=change(body,"self.phase = Self::first_phase(inline_size, empty, self.resume.is_some());\n                    }","""self.phase = Self::first_phase(inline_size, empty, self.resume.is_some());
                    }
save_cold(45,&d,&[phase_tag(&self.phase),self.independent as u32,self.resume.is_some() as u32]);""")
    body=change(body,"match self.resume.as_mut().unwrap().check(","let answer=self.resume.as_mut().unwrap().check(")
    body=change(body,"                        &mut self.in_source_order,\n                    ) {","""                        &mut self.in_source_order,
                    );let d=cold_input(&[optional(answer),self.in_source_order.len() as u32]);
                    match answer {""")
    body=change(body,"None => {\n                            #[cfg(debug_assertions)]","None => {save_cold(46,&d,&[phase_tag(&self.phase),1]);\n                            #[cfg(debug_assertions)]")
    body=change(body,"                        Some(false) => {}","                                Some(false) => {}")
    body=change(body,"                        Some(false) => {}\n                    }","""                        Some(false) => {}
                    }
                    if answer.is_some(){save_cold(46,&d,&[phase_tag(&self.phase)]);}""")
    body=change(body,"let inline = item.fitted_inline(offer, sizes);","""let d=fit_request(item,fitted_minimum as u32,offer,sizes);let inline = item.fitted_inline(offer, sizes);""")
    body=change(body,"if !fitted_minimum {\n                        item.cross = Some(inline);\n                    }","""let mut store=false;if !fitted_minimum {store=true;item.cross=Some(inline);}
                    save_cold(47,&d,&[inline.raw() as u32,store as u32,fitted_minimum as u32]);""")
    body=change(body,"Phase::Minimum => {\n                    if self.i","Phase::Minimum => {\n                    let mut d=self.minimum_input(ctx);if self.i")
    body=change(body,"if let Some((offer, question)) = item.fit_inline_question(","save_cold(48,&d,&[101,self.i as u32]);d[5]=0;if let Some((offer, question)) = item.fit_inline_question(")
    body=change(body,"self.phase = Phase::MinimumFitAnswer(offer);","self.phase = Phase::MinimumFitAnswer(offer);d[5]=1;save_cold(48,&d,&[phase_tag(&self.phase),self.i as u32]);")
    body=change(body,"                            self.phase = Phase::MinimumAnswer;","                            self.phase = Phase::MinimumAnswer;save_cold(48,&d,&[phase_tag(&self.phase),self.i as u32]);")
    body=change(body,"                }\n                Phase::MinimumFitAnswer(offer) =>","                save_cold(48,&d,&[phase_tag(&self.phase),self.i as u32]);}\n                Phase::MinimumFitAnswer(offer) =>")
    body=change(body,"Some(item.fitted_inline(offer, sizes)),","""Some({let v=item.fitted_inline(offer,sizes);save_cold(49,&fit_request(item,0,offer,sizes),&[phase_tag(&self.phase),v.raw() as u32]);v}),""")
    body=change(body,"                    self.proved &= a != 1","                    let mut d=cold_input(&[self.proved as u32,a as u32,(ctx.child_proof==Some(HeightProof::Unproved)) as u32,0,self.i as u32]);self.proved &= a != 1")
    body=change(body,"self.targets[self.i].css.min = item.minimum.unwrap();","d[3]=raw(item.minimum);self.targets[self.i].css.min = item.minimum.unwrap();")
    body=change(body,"self.phase = Phase::Minimum;","self.phase = Phase::Minimum;save_cold(50,&d,&[phase_tag(&self.phase),self.proved as u32,self.targets[self.i-1].css.min.raw() as u32,self.i as u32]);")
    body=change(body,"let fitted = item.fitted_inline(","""let [tag,w]=availability(offer);let mut d=fit_request(item,tag,U::from_raw(w as i32),sizes);
d[5]=item.uses_ratio_content_floor(style) as u32;d[6]=style.leaf_sizing.is_replaced() as u32;
let selected;let fitted = item.fitted_inline(""")
    body=change(body,"                        match offer {","                        {selected=match offer {")
    body=change(body,"                            Available::MinContent => sizes.min_content,\n                        },","                            Available::MinContent => sizes.min_content,\n                        };selected},")
    body=change(body,"if !measure {\n                        item.cross = Some(fitted);","let mut store=false;if !measure {store=true;item.cross = Some(fitted);")
    body=change(body,"self.phase = Phase::CrossAnswer(measure);","""self.phase = Phase::CrossAnswer(measure);save_cold(51,&d,&[phase_tag(&self.phase),measure as u32,store as u32,selected.raw() as u32,fitted.raw() as u32,(item.uses_ratio_content_floor(style)&&!style.leaf_sizing.is_replaced()) as u32]);""")
    body=change(body,"if !self.forward_descendant(ctx) {","let forwarded=self.forward_descendant(ctx);let d=cold_input(&[phase_tag(&self.phase),self.i as u32,forwarded as u32]);if !forwarded {",2)
    for phase in ["Place","ResolvePositioned"]:
        needle="self.phase = Phase::"+phase+";\n                    }"
        pos=body.rindex(needle)
        body=body[:pos]+needle+"save_cold(52,&d,&[phase_tag(&self.phase),self.i as u32]);"+body[pos+len(needle):]
    body=change(body,"let node = self\n                        .extras","let d=cold_input(&[self.i as u32,self.extras.as_ref().map_or(0,|e|e.positioned.len() as u32)]);let node = self\n                        .extras")
    body=change(body,"                    self.position(node, ctx, parent);","                    self.position(node, ctx, parent);save_cold(53,&d,&[phase_tag(&self.phase),1]);")
    body=change(body,"self.phase = Phase::ResolvePositioned;\n                    }\n                }\n                Phase::ResolvePositioned","self.phase = Phase::ResolvePositioned;save_cold(53,&d,&[phase_tag(&self.phase)]);\n                    }\n                }\n                Phase::ResolvePositioned")
    body=change(body,"let resume = self.resume.as_mut().unwrap();","let mut d=cold_input(&[self.independent as u32]);let resume = self.resume.as_mut().unwrap();")
    body=change(body,"match resume.place(ctx, &self.c, &self.placed) {","d[1]=3;d[2]=2;save_cold(54,&d,&[3]);let placed=resume.place(ctx,&self.c,&self.placed);d[1]=optional(placed);if placed==Some(true){save_cold(54,&d,&[4]);}d[2]=0;match placed {")
    body=change(body,"return match self.restart(ctx, parent) {","save_cold(54,&d,&[0]);return match self.restart(ctx, parent) {",3)
    body=change(body,"Some(false) => continue,","Some(false) => {save_cold(54,&d,&[1]);continue},")
    body=change(body,"self.main = height;","d[2]=1;d[3]=height.raw() as u32;d[4]=raw(self.c.inner[0]);self.main = height;")
    body=change(body,"self.placed = joined;","self.placed = joined;save_cold(54,&d,&[2,self.main.raw() as u32,self.cross.raw() as u32]);")
    p.write_text(body+"\n"+(BASE/"adapter/cold_wire.rs").read_text()+"""
fn save_cold(op:u64,d:&[u32],r:&[u32]){
 if !cfg!(target_arch="wasm32"){
 let mut row=vec![op,64,8];row.extend(d.iter().chain(r).map(|&x|x as u64));row.resize(75,0);
 crate::trace::save(&row);
 }
}
""")

def adapt(src,replace):
    p=src/"layout/cold.rs"
    body=p.read_text()
    i=body.index("                    if let Some(renders)")
    j=body.index("                Phase::InlineSize =>",i)
    body=body[:i]+"""
let scanned=self.children.scan_text(ctx.tree,ctx.node);
let q=cold(45,&self.text_request(ctx,inline_size,scanned));
self.independent=q[1]!=0;
if q[2]==0{self.resume=None;}
if q[0]!=0{self.phase=next_phase(q[0]);}
}
Phase::ResumeCheck=>{
let answer=self.resume.as_mut().unwrap().check(ctx,&self.c,&mut self.in_source_order);
let q=cold(46,&cold_input(&[optional(answer),self.in_source_order.len() as u32]));
self.fast=q[2]!=0;
self.phase=next_phase(q[0]);
if q[1]!=0{
 #[cfg(debug_assertions)]
 {budget.layout_work.scroll_rectangles+=self.scroll_visits().saturating_sub(*before_scroll);*before_scroll=0;}
 if let Err(e)=self.restart(ctx,parent){return Some(e.into());}
}
}
"""+body[j:]
    i=body.index("                Phase::BaseFitAnswer(offer, fitted_minimum)")
    j=body.index("                Phase::ResolvePositioned =>",i)
    body=body[:i]+"""
Phase::BaseFitAnswer(offer,minimum)=>{
 let FrameAnswer::Intrinsic(sizes)=child_answer(ctx) else{panic!("expected the flex item's intrinsic inline sizes")};
 let it=self.items.last_mut().unwrap();
 let q=cold(47,&fit_request(it,minimum as u32,offer,sizes));
 if q[1]!=0{it.cross=Some(u(q[0]));}
 let style=ctx.tree.style(it.node);
 if let Some(question)=self.measure_base(ctx,parent,style,(q[2]!=0).then_some(u(q[0]))){return Some(FrameStep::Ask(question));}
}
Phase::Minimum=>{
 let mut d=self.minimum_input(ctx);
 let mut q=cold(48,&d);
 let mut fit=None;
 if q[0]==101{
  let it=&self.items[self.i];
  fit=it.fit_inline_question(ctx.tree.style(it.node),&self.c,ctx,self.space.env,true);
  d[5]=fit.is_some() as u32;q=cold(48,&d);
 }
 self.i=q[1] as usize;
 match q[0]{
  10=>{let (offer,question)=fit.unwrap();self.phase=Phase::MinimumFitAnswer(offer);return Some(FrameStep::Ask(question));},
  11=>{self.phase=next_phase(q[0]);let it=&self.items[self.i];return Some(FrameStep::Ask(it.content_question(ctx.tree.style(it.node),&self.c,ctx,self.space.env,None)));},
  _=>self.phase=next_phase(q[0])
 }
}
Phase::MinimumFitAnswer(offer)=>{
 let FrameAnswer::Intrinsic(sizes)=child_answer(ctx) else{panic!("expected the flex item's intrinsic inline sizes")};
 let it=&self.items[self.i];
 let q=cold(49,&fit_request(it,0,offer,sizes));
 self.phase=next_phase(q[0]);
 return Some(FrameStep::Ask(it.content_question(ctx.tree.style(it.node),&self.c,ctx,self.space.env,Some(u(q[1])))));
}
Phase::MinimumAnswer=>{
 let it=&mut self.items[self.i];
 it.read_content(ctx,self.space.available[a],&self.c);
 let q=cold(50,&cold_input(&[self.proved as u32,a as u32,(ctx.child_proof==Some(HeightProof::Unproved)) as u32,it.minimum.unwrap().raw() as u32,self.i as u32]));
 self.phase=next_phase(q[0]);self.proved=q[1]!=0;self.targets.set_min(self.i,q[2] as i32);self.i=q[3] as usize;
}
Phase::CrossFitAnswer(offer)=>{
 let FrameAnswer::Intrinsic(sizes)=child_answer(ctx) else{panic!("expected hypothetical cross contributions")};
 let item=&mut self.items[self.i];let style=ctx.tree.style(item.node);
 let [tag,w]=availability(offer);
 let mut d=fit_request(item,tag,u(w),sizes);
 d[5]=item.uses_ratio_content_floor(style) as u32;d[6]=style.leaf_sizing.is_replaced() as u32;
 let q=cold(51,&d);
 if q[2]!=0{item.cross=Some(u(q[4]));}
 let mut question=item.layout_question(style,&self.c,self.space.env,self.targets[self.i].size,None,q[1]!=0,q[5]!=0);
 let (QuestionKind::Measure(space)|QuestionKind::Layout(space))=&mut question.kind else{unreachable!()};
 space.fixed[0]=Some((u(q[4]),Definite(true)));space.available[0]=Available::Definite(u(q[4]));
 self.phase=match q[0]{15=>Phase::CrossAnswer(q[1]!=0),_=>unreachable!()};
 return Some(FrameStep::Ask(question));
}
Phase::Descendants|Phase::PositionedDescendants=>{
 let forwarded=self.forward_descendant(ctx);
 let q=cold(52,&cold_input(&[phase_tag(&self.phase),self.i as u32,forwarded as u32]));
 self.phase=next_phase(q[0]);self.i=q[1] as usize;
}
Phase::Positioned=>{
 let q=cold(53,&cold_input(&[self.i as u32,self.extras.as_ref().map_or(0,|e|e.positioned.len() as u32)]));
 self.phase=next_phase(q[0]);
 if q[1]!=0{let node=self.extras.as_ref().unwrap().positioned[self.i];self.position(node,ctx,parent);}
}
"""+body[j:]
    i=body.index("                Phase::PositionedDescendants =>")
    j=body.index("                _ => unreachable!(),",i)
    body=body[:i]+body[j:]
    i=body.index("            let resume = self.resume.as_mut()")
    j=body.index("            return Some(self.finish_fragment(ctx, parent));",i)
    body=body[:i]+"""
let mut d=cold_input(&[self.independent as u32,3,2]);
let mut q=cold(54,&d);
let mut saved=None;
if q[0]==3{
 d[1]=optional(self.resume.as_mut().unwrap().place(ctx,&self.c,&self.placed));
 q=cold(54,&d);
}
if q[0]==4{
 saved=self.resume.take().unwrap().finish(ctx,&self.c);
 d[2]=saved.is_some() as u32;
 if let Some((_,h,_))=&saved{d[3]=h.raw() as u32;d[4]=raw(self.c.inner[0]);}
 q=cold(54,&d);
}
match q[0]{
 0=>{
   #[cfg(debug_assertions)]
   {budget.layout_work.scroll_rectangles+=self.scroll_visits().saturating_sub(*before_scroll);*before_scroll=0;}
   return match self.restart(ctx,parent){Ok(())=>None,Err(e)=>Some(e.into())};
 },
 1=>continue,
 2=>{let (joined,_,baselines)=saved.unwrap();self.main=u(q[1]);self.cross=u(q[2]);self.baselines=baselines;self.placed=joined;},
 _=>unreachable!()
}
"""+body[j:]
    p.write_text(body+"\n"+(BASE/"adapter/cold_wire.rs").read_text()+"""
fn cold(op:u32,d:&[u32])->[u32;8]{
 let mut q=[0;8];flex_k::fx_layout_cold(op,d,&mut q).unwrap();q
}
""")
