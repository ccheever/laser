from pathlib import Path
from advance import change
BASE=Path(__file__).resolve().parent
def views(src):
    p=src/"resume.rs"
    p.write_text(p.read_text().replace("\nfn item_request(","\npub(crate) fn item_request("))
    with (src/"layout.rs").open("a") as f:
        f.write("\n"+(BASE/"adapter/dispatch_wire.rs").read_text())

def trace(src):
    views(src)
    p=src/"layout.rs"
    body=p.read_text()
    body=change(body,"if steps >= limit || !budget.charge(1) {","if !trace_credit(steps,limit,budget) {",2)
    body=change(body,"Phase::BaseAnswer(natural) => {\n                charge!();","""Phase::BaseAnswer(natural) => {
                charge!();let d=self.response_input(ctx,natural);let mut read=false;""")
    i=body.index("let d=self.response_input")
    j=body.index("            Phase::CrossAnswer(measure) =>",i)
    before=body[i:j]
    before=change(before,"item.read_content(","read=true;item.read_content(",2)
    before=before[:before.rindex("            }")]+"""
let it=self.items.last().unwrap();
let mut r=[phase_tag(&self.phase),it.final_id.is_some() as u32,self.proved as u32,it.natural_cross as u32,0,0,read as u32];
if !read{r[4]=raw(it.base);r[5]=it.deferred as u32;}
save_dispatch(40,&d,&r);
}
"""
    body=body[:i]+before+body[j:]
    body=change(body,"self.independent = self.independent\n                            &&","""let d=self.collect_input(ctx,parent,node,s);let mut r=[0;10];
                        self.independent = self.independent
                            &&""")
    body=change(body,"if let Err(error) = self.admission.item(","r[9]=1;if let Err(error) = self.admission.item(")
    body=change(body,"if s.order == 0 {","if s.order == 0 {r[6]=1;r[7]=ctx.tree.children(ctx.node).len() as u32;")
    body=change(body,"ord.insert((s.order, len), node);","r[6]=2;r[7]=len as u32;r[8]=s.order as u32;ord.insert((s.order, len), node);")
    body=change(body,"self.extras().positioned.push(node);\n                        }","""r[6]=3;self.extras().positioned.push(node);
                        }
r[0]=phase_tag(&self.phase);r[1]=self.independent as u32;r[2..6].copy_from_slice(&count_words(self.flex_count,self.sole_flex));save_dispatch(34,&d,&r);""")
    body=change(body,"self.fast &= self.admission.finish(ctx.node).is_none();\n                        self.phase = Phase::Base;","""let mut d=event(&[self.fast as u32]);
self.fast &= {let ok=self.admission.finish(ctx.node).is_none();d[1]=(!ok) as u32;ok};
self.phase = Phase::Base;save_dispatch(35,&d,&[phase_tag(&self.phase),self.fast as u32]);""")
    body=change(body,"                if self.items.is_empty() {","                let reserve=self.reserve_input();let mut req=[0;3];if self.items.is_empty() {")
    body=change(body,"self.items.reserve(items);","req[0]=items as u32;self.items.reserve(items);")
    body=change(body,"self.targets.reserve(items);","req[1]=items as u32;self.targets.reserve(items);")
    body=change(body,"                if let Some(node) = next {","""                if next.is_some(){req[2]=if self.in_source_order.len() < reserve[1] as usize {1}else{2};}save_dispatch(36,&reserve,&req);
                if let Some(node) = next {""")
    body=change(body,"                    let mut item =\n                        match Item::new","""                    save_dispatch(37,&empty_input(ctx,node,s),&[empty_box as u32]);
                    let mut item =
                        match Item::new""")
    body=change(body,"if self.flex_count == 1\n                        &&","let d=self.sole_input(node,&item,parent,s);let mut shortcut=false;if self.flex_count == 1\n                        &&")
    body=change(body,"item.base = item.minimum;","shortcut=true;item.base = item.minimum;")
    body=change(body,"let mut fitted_minimum = false;","save_dispatch(38,&d,&[shortcut as u32]);let mut fitted_minimum = false;")
    body=change(body,"if fit.is_none()","let d=fit_input(&item,s,fit.is_some());let mut retry=false;if fit.is_none()")
    body=change(body,"fit = item.fit_inline_question(s, &self.c, ctx, self.space.env, true);","retry=true;fit = item.fit_inline_question(s, &self.c, ctx, self.space.env, true);")
    body=change(body,"                    self.items.push(item);","                    save_dispatch(39,&d,&[retry as u32]);self.items.push(item);")
    p.write_text(body+"""
fn save_dispatch(op:u64,d:&[u32],r:&[u32]){
 if !cfg!(target_arch="wasm32"){
 let mut row=vec![op,48,10];
 row.extend(d.iter().chain(r).map(|&x|x as u64));
 row.resize(61,0);
 crate::trace::save(&row);
 }
}
fn trace_credit(steps:u32,limit:u32,budget:&mut Budget)->bool{
 let d=charge_input(steps,limit,budget);
 let ok=steps<limit&&budget.charge(1);
 save_dispatch(33,&d,&[ok as u32,steps+ok as u32,budget.remaining,budget.spent]);ok
}
#[test]
fn credit_endpoints(){
 for remaining in [0,1,2,u32::MAX]{
  for spent in [0,1,u32::MAX-1,u32::MAX]{
   for limit in [0,1,2,u32::MAX]{
    for steps in [0,1,2,u32::MAX-1,u32::MAX]{
      let mut budget=Budget::new(remaining);budget.spent=spent;
      trace_credit(steps,limit,&mut budget);
    }
   }
  }
 }
}
""")
    p=src/"layout/cold.rs"
    body=change(p.read_text(),"if *steps >= limit || !budget.charge(1) {","if !trace_credit(*steps,limit,budget) {",2)
    body=change(body,"| Phase::Finish => return None,\n                _ => {}","""| Phase::Finish => {save_dispatch(41,&event(&[phase_tag(&self.phase)]),&[1]);return None},
                _ => {save_dispatch(41,&event(&[phase_tag(&self.phase)]),&[0]);}""")
    p.write_text(body)

def adapt(src,replace):
    views(src)
    p=src/"layout.rs"
    body=p.read_text()
    body=change(body,"if steps >= limit || !budget.charge(1) {","if !consume(&mut steps,limit,budget) {",2)
    body=change(body,"                steps += 1;","")
    i=body.index("                if natural {",body.index("Phase::BaseAnswer(natural) =>"))
    j=body.index("            Phase::CrossAnswer(measure) =>",i)
    body=body[:i]+"""
let q=dispatch(40,&self.response_input(ctx,natural));
let last=self.items.len()-1;
if q[1]!=0 {
 let FrameAnswer::Layout(id)=child_answer(ctx) else{unreachable!()};
 self.hold_final(ctx.arena,last,id);
}
self.proved=q[2]!=0;
let item=&mut self.items[last];let node=item.node;
item.natural_cross=q[3]!=0;
match q[6]{
 0=>{item.base=Some(u(q[4]));item.deferred=q[5]!=0;},
 1=>item.read_content(ctx,self.space.available[a],&self.c),
 _=>unreachable!()
}
self.add_to_line(parent,ctx.tree.style(node));self.phase=next_phase(q[0]);
}
"""+body[j:]
    i=body.index("                        self.independent = self.independent")
    j=body.index("                    Some(None) => {}",i)
    body=body[:i]+"""
let r=dispatch(34,&self.collect_input(ctx,parent,node,s));
self.phase=next_phase(r[0]);self.independent=r[1]!=0;
self.flex_count=r[2] as u8;
self.sole_flex=(r[3]!=0).then_some(NodeKey{index:r[4],generation:r[5]});
if r[9]!=0{
 if let Err(e)=self.admission.item(node,parent,s,&self.c,ctx.tree.calc_table()){finish_return!(e.into());}
}
match r[6]{
 1=>self.in_source_order.push_back(node,r[7] as usize),
 2=>{self.extras().ordered.insert((r[8] as i32,r[7] as usize),node);},
 3=>self.extras().positioned.push(node),
 _=>unreachable!()
}
}
"""+body[j:]
    body=change(body,"self.fast &= self.admission.finish(ctx.node).is_none();\n                        self.phase = Phase::Base;","""let d=event(&[self.fast as u32,self.admission.finish(ctx.node).is_some() as u32]);
let q=dispatch(35,&d);
self.phase=next_phase(q[0]);self.fast=q[1]!=0;""")
    i=body.index("                // The lists of items take")
    j=body.index("                    let mut item =",i)
    body=body[:i]+"""
let r=dispatch(36,&self.reserve_input());
if r[0]!=0{self.items.reserve(r[0] as usize);}
if r[1]!=0{self.targets.reserve(r[1] as usize);}
let next=match r[2]{
 0=>None,
 1=>self.in_source_order.pop_front(),
 2=>self.extras().ordered.pop_first().map(|(_,n)|n),
 _=>unreachable!()
};
if let Some(node)=next{
 let s=ctx.tree.style(node);
 let empty_box=dispatch(37,&empty_input(ctx,node,s))[0]!=0;
"""+body[j:]
    i=body.index("                    // Sole flexible item theorem")
    j=body.index("                    let mut fitted_minimum",i)
    body=body[:i]+"""
if dispatch(38,&self.sole_input(node,&item,parent,s))[0]!=0{item.base=item.minimum;}
"""+body[j:]
    i=body.index("                    if fit.is_none()")
    j=body.index("                        fit = item.fit_inline_question",i)
    body=body[:i]+"""
if dispatch(39,&fit_input(&item,s,fit.is_some()))[0]!=0{
"""+body[j:]
    body+="""
fn dispatch(op:u32,d:&[u32])->[u32;10]{
 let mut q=[0;10];flex_k::fx_layout_dispatch(op,d,&mut q).unwrap();q
}
fn consume(steps:&mut u32,limit:u32,budget:&mut Budget)->bool{
 let q=dispatch(33,&charge_input(*steps,limit,budget));
 *steps=q[1];budget.remaining=q[2];budget.spent=q[3];q[0]!=0
}
"""
    p.write_text(body)
    p=src/"layout/cold.rs"
    body=p.read_text()
    i=body.index("    #[cold]")
    j=body.index("    #[inline]\n    pub(super) fn ask_place",i)
    body=body[:i]+body[j:]
    i=body.index("            match self.phase {",body.index("fn step_cold_loop"))
    j=body.index("            if *steps >= limit",i)
    body=body[:i]+"""
if dispatch(41,&event(&[phase_tag(&self.phase)]))[0]!=0{return None;}
"""+body[j:]
    body=change(body,"if *steps >= limit || !budget.charge(1) {","if !consume(steps,limit,budget) {",2)
    body=change(body,"            *steps += 1;","",2)
    p.write_text(body)
