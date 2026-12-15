from pathlib import Path
from advance import change
BASE=Path(__file__).resolve().parent/"adapter"

def trace(src):
    p=src/"layout/cold.rs"
    body=change(p.read_text(),"save_dispatch(41,&event(&[phase_tag(&self.phase)]),&[1]);","record_route(&self.phase,self.resume.is_some(),true);save_dispatch(41,&event(&[phase_tag(&self.phase)]),&[1]);")
    body=change(body,"save_dispatch(41,&event(&[phase_tag(&self.phase)]),&[0]);","record_route(&self.phase,self.resume.is_some(),false);save_dispatch(41,&event(&[phase_tag(&self.phase)]),&[0]);")
    p.write_text(body)
    p=src/"layout.rs"
    body=change(p.read_text(),"if self.resume.is_some() {\n                if let Some(step) = self.finish_resume(","if self.resume.is_some() {record_route(&self.phase,true,true);\n                if let Some(step) = self.finish_resume(")
    body=change(body,"self.phase = Phase::BaseFitAnswer(offer, fitted_minimum);","""self.phase = Phase::BaseFitAnswer(offer, fitted_minimum);
save_route(66,[d[0],fitted_minimum as u32,0,0],[phase_tag(&self.phase),fitted_minimum as u32,0,0,0,0]);""")
    body=change(body,"if let Some((offer, question)) = fit {","if fit.is_none(){save_route(66,[d[0],0,0,0],[phase_tag(&self.phase),0,0,0,0,0]);}if let Some((offer, question)) = fit {")
    p.write_text(body+"\n"+(BASE/"route_observe.rs").read_text())

def adapt(src,replace):
    p=src/"layout.rs"
    body=p.read_text()
    i=body.index("impl SmallLines {")
    j=body.index("pub(crate) use crate::geometry::SourceOrder;",i)
    body=body[:i]+(BASE/"route_slots.rs").read_text()+"\n"+body[j:]
    i=body.index("        // Handle resuming from a child answer")
    j=body.index("    #[inline(never)]\n    fn ask_cross",i)
    # Use the projections installed by the other phase adapters. The
    # dispatch loop asks K for an action and returns after one request.
    actions=body[i:j]
    def take(a,b):
        start=actions.index(a)
        return actions[start:actions.index(b,start)]
    base_answer=take("let q=dispatch(40,","            Phase::CrossAnswer")
    collect=take("                match self.children.step(ctx.tree)", "        // 2. Base")
    collect=collect[:collect.index("                        break;")]+"}\n}"
    base=take("let r=dispatch(36,", "        // 3. Line")
    base=base[:base.index("                    break;")]+"}"
    base=change(base,"                    if let Some((offer, question)) = fit {", """let selected=route(66,[d_fit as u32,fitted_minimum as u32,0,0]);
if selected[0]==6{
 let (offer,question)=fit.unwrap();""")
    base=change(base,"if dispatch(39,&fit_input(&item,s,fit.is_some()))","let d_fit=fit.is_some();if dispatch(39,&fit_input(&item,s,d_fit))")
    base=change(base,"Phase::BaseFitAnswer(offer, fitted_minimum)","Phase::BaseFitAnswer(offer, selected[1]!=0)")
    line=take("let q=advance(28,", "if matches!(self.phase,Phase::Minimum)")
    line=change(line,"self.cross=u(q[1]);break;", "self.cross=u(q[1]);continue;")
    cross=take(" let q=self.lookup(29,", "        // 4. Pack")
    cross=cross[:cross.index(" _=>unreachable!()")]+" _=>unreachable!()\n}"
    cross=change(cross,"read_long(&q,3);break;","read_long(&q,3);")
    template=(BASE/"route_step.rs.in").read_text()
    for tag,code in [("base_response",base_answer),("collect",collect),("base",base),("line",line),("cross",cross)]:
        template=change(template,"// "+tag+"\n",code+"\n")
    p.write_text(body[:i]+template+"\n"+body[j:])
