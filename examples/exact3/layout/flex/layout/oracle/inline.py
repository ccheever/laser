from pathlib import Path
from advance import change
BASE=Path(__file__).resolve().parent
def trace(src):
    p=src/"layout/cold.rs"
    body=p.read_text()
    body=change(body,"let mut input = intrinsic_input","let mut ignore=false;let mut input = intrinsic_input")
    body=change(body,"input.ignore_preferred_inline_size = true;","ignore=true;input.ignore_preferred_inline_size = true;")
    body=change(body,"return Some(FrameStep::Ask(Question {\n                        node: ctx.node,","""save_inline(42,&self.inline_input(parent,ctx,0,0),&[phase_tag(&self.phase),ignore as u32]);
return Some(FrameStep::Ask(Question {
                        node: ctx.node,""")
    body=change(body,"if let Err(error) = self.c.set_intrinsic_inline(","""let mut trace_input=None;
if let Err(error) = self.c.set_intrinsic_inline(""")
    body=change(body,"                        !self.space.ignore_own_size[1],","""                        {let transfer=!self.space.ignore_own_size[1];trace_input=Some(transfer);transfer},""")
    body=change(body,"let mut trace_input=None;","let before=self.inline_input(parent,ctx,sizes.min_content.raw() as u32,sizes.max_content.raw() as u32);let mut trace_input=None;")
    body=change(body,"                        return Some(error.into());\n                    }\n                    if was_kw_definite {","""                        save_inline(43,&before,&[border.raw() as u32,was_kw_definite as u32,trace_input.unwrap() as u32]);
                        return Some(error.into());
                    }
                    save_inline(43,&before,&[border.raw() as u32,was_kw_definite as u32,trace_input.unwrap() as u32]);
                    let after=self.inline_input(parent,ctx,border.raw() as u32,was_kw_definite as u32);
                    if was_kw_definite {""")
    body=change(body,"Err(error) => return Some(error.into()),\n                        };\n                    }\n                    self.phase = Phase::Collect;","""Err(error) => {record_inline(self,&after,Some(&error));return Some(error.into())},
                        };
                    }
                    self.phase = Phase::Collect;
                    record_inline(self,&after,None);""")
    p.write_text(body+"\n"+(BASE/"adapter/inline_wire.rs").read_text()+"""
fn record_inline(v:&Layout,d:&[u32],error:Option<&UnitDiagnostic>){
 let [tag,offer]=availability(v.space.available[0]);
 let status=match error{None=>0,Some(UnitDiagnostic::NanInput)=>1,Some(UnitDiagnostic::Saturated)=>2,Some(UnitDiagnostic::NeedsIntrinsicSize)=>7,_=>panic!()};
 save_inline(44,d,&[tag,offer,bits(v.c.definite),v.c.gap[0].raw() as u32,status,if error.is_some(){0}else{phase_tag(&v.phase)}]);
}
fn save_inline(op:u64,d:&[u32],q:&[u32]){
 if !cfg!(target_arch="wasm32"){
 let mut row=vec![op,d.len() as u64,6];
 row.extend(d.iter().chain(q).map(|&x|x as u64));row.resize(3+d.len()+6,0);
 crate::trace::save(&row);
 }
}
""")
def adapt(src,replace):
    p=src/"layout/cold.rs"
    body=p.read_text()
    i=body.index("                    self.phase = Phase::InlineSizeAnswer;")
    j=body.index("                Phase::BaseFitAnswer",i)
    body=body[:i]+"""
let q=inline_step(42,&self.inline_input(parent,ctx,0,0));
let mut input=intrinsic_input(ctx.tree,ctx.node,&self.space);
if q[1]!=0{input.ignore_preferred_inline_size=true;input.ignore_inline_bounds=true;}
self.phase=next_phase(q[0]);
return Some(FrameStep::Ask(Question{node:ctx.node,solver:Solver::Flex,kind:QuestionKind::Intrinsic(input)}));
}
Phase::InlineSizeAnswer=>{
let FrameAnswer::Intrinsic(sizes)=child_answer(ctx) else{panic!("expected intrinsic flex sizes")};
let first=inline_step(43,&self.inline_input(parent,ctx,sizes.min_content.raw() as u32,sizes.max_content.raw() as u32));
if let Err(e)=self.c.set_intrinsic_inline(parent,u(first[0]),first[2]!=0,ctx.tree.calc_table()){return Some(e.into())}
let q=inline_step(44,&self.inline_input(parent,ctx,first[0],first[1]));
self.space.available[0]=match q[0]{0=>Available::MaxContent,1=>Available::MinContent,2=>Available::Definite(u(q[1])),_=>unreachable!()};
self.c.definite=[q[2]&1!=0,q[2]&2!=0];self.c.gap[0]=u(q[3]);
if let Err(e)=check(q[4]){return Some(e.into())}
self.phase=next_phase(q[5]);
}
"""+body[j:]
    p.write_text(body+"\n"+(BASE/"adapter/inline_wire.rs").read_text()+"""
fn inline_step(op:u32,d:&[u32])->[u32;6]{
 let mut q=[0;6];flex_k::fx_layout_inline(op,d,&mut q).unwrap();q
}
""")
