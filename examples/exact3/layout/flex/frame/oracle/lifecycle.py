from geo import wrap
from rules import change
import re

FACTORIES=["flex_factory","measured_flex_factory","row_factory","measured_row_factory","general_flex_factory"]

def wire(src,linked,base):
    from check import simple
    path=src/"lib.rs"
    s=path.read_text()+"\n"+(base/"adapter/input.rs").read_text()
    if linked:
        begin=s.index("    fn new(kind:")
        s=s[:begin]+s[s.index("    #[cold]",begin):]
        s=change(s,"    enable_fast: bool,","    owner: flex_k::FxSolver,")
        s=change(s,"    children: fn(NodeKey) -> BoxChildren,\n","")
        replace=simple.patch.support.replace
        def edit(name,text):
            nonlocal s
            s=replace(s,name,text)
        for j,name in enumerate(FACTORIES):
            start=s.index("pub fn "+name+"(")
            end=s.index(")",start)
            s=s[:start]+change(s[start:end],"_: NodeKey","node: NodeKey")+s[end:]
            edit(name,"f_make("+str(j)+",node,kind)")
        edit("register_flex","registry.flex=match flex_k::fx_register_flex().unwrap(){0=>flex_factory,1=>measured_flex_factory,2=>row_factory,3=>measured_row_factory,4=>general_flex_factory,_=>unreachable!()};")
        edit("prepare_for_pool","self.f_reset(None)")
        edit("recycle","self.f_reset(Some((_node,kind)))")
        edit("finished_children","""let independent=match &self.state{State::Layout(f)=>f.independent,_=>false};
        if f_run(3,&f_d(&[self.owner.frame.state,independent as u32]))[0]!=0{run.keep();}""")
        edit("resume","""let mut d=f_d(&[self.owner.frame.state,self.owner.frame.question]);
        if f_run(4,&d)[0]==0{return false;}
        let State::Initial(QuestionKind::Layout(space),_)=&self.state else{unreachable!()};
        let draft=saved.placements().and_then(|ctx|resume::Resume::new(ctx,space));
        d[2]=draft.is_some() as u32;
        self.resume=draft.map(|r|Box::new(r) as _);
        let q=f_run(4,&d);
        flex_k::fx_f_commit(&mut self.owner.frame,4,0,&q).unwrap();
        self.owner.frame.has_resume!=0""")
        edit("allows_cold_inline_dispatch","f_run(5,&f_d(&[self.owner.frame.enable_fast as u32]))[0]!=0")
        edit("try_answer_cold_inline","""if f_run(5,&f_d(&[self.owner.frame.enable_fast as u32]))[0]==0{return None;}
        simple_inline::try_answer_simple_flex(kind,ctx,cold,budget)""")
        edit("check_nested_scroll_break","f_run(9,&f_nested(tree,node))[0]!=0")
        for name,part in [("init_state","init"),("step","step"),("step_intrinsic","intrinsic")]:
            edit(name,(base/f"adapter/{part}.rs").read_text())
        s+="\n"+(base/"adapter/driver.rs").read_text()
        for file in ("layout.rs", "intrinsic.rs"):
            unit=src/file
            body=unit.read_text()
            assert "BoxChildren" in body
            unit.write_text(body.replace("BoxChildren", "crate::FrameChildren"))
        layout=src/"layout.rs"
        # Count the actual line decision, including which node it belongs to.
        w=change(layout.read_text(),
            "if let Some(counts)=budget.flex_paths.as_mut().filter(|c|c.node==ctx.node){\n match resolution{Lengths::Stack(_)=>counts.stack+=1,Lengths::General(_)=>counts.general+=1}",
            """if let Some(counts)=budget.flex_paths.as_mut(){
 let mut paths=[counts.stack,counts.general];
 if flex_k::fx_flex_paths(crate::f_key(counts.node),crate::f_key(ctx.node),&q,&mut paths).unwrap(){
     [counts.stack,counts.general]=paths;
 }""")
        layout.write_text(w)
    else:
        s=trace(s)+"\n"+(base/"records.rs").read_text()+"\n"+(base/"samples.rs").read_text()
    path.write_text(s)

def trace(s):
    for j,name in enumerate(FACTORIES):
        text=s[s.index("pub fn "+name+"("):].split("\n}",1)[0]
        opts=[1,int("true" in text),int("BoxChildren::measured" in text),int("Whole(" in text),0]
        s=wrap(s,name,0,"",f"f_save(0,&f_d(&[{j}]),&{opts});")
        s=s.replace("let answer=(||{","let answer=(||->Result<Box<dyn SolverFrame>,LayoutRefusal>{",1)
    s=wrap(s,"register_flex",0,"","f_save(0,&f_d(&[5]),&[1,1,0,0,1]);")
    s=wrap(s,"check_nested_scroll_break",0,"let d=f_nested(tree,node);","f_save(9,&d,&[answer as u32]);")
    s=change(s,"Self::check_nested_scroll_break(ctx.tree, ctx.node)","""{f_save(6,&d,&[4]);let nested=Self::check_nested_scroll_break(ctx.tree,ctx.node);d[5]=nested as u32;nested}""")
    s=change(s,"            return Some(FrameStep::Refuse(","            q[0]=1;return Some(FrameStep::Refuse(")
    s=change(s,"                let space = *space;","                q=[2,1,1];let space = *space;")
    s=change(s,"                let input = *input;","                q[0]=3;let input = *input;")
    s=wrap(s,"init_state",0,"let mut d=f_start(&self.state,parent);let mut q=[0;3];","f_save(6,&d,&q);")
    s=change(s,"while steps < limit && budget.charge(1) {","""while {let d=f_d(&[steps,limit,budget.remaining]);let mut charge=0;
        let go=steps<limit && {charge=1;budget.charge(1)};f_save(8,&d,&[go as u32,charge]);go} {""")
    s=change(s,"State::Layout(layout) => layout.take_scratch(),","State::Layout(layout) => {mode=2;layout.take_scratch()},")
    s=s.replace("=> core::mem::take(scratch),","=> {mode=1;core::mem::take(scratch)},")
    for op,name in [(1,"prepare_for_pool"),(2,"recycle")]:
        s=wrap(s,name,0,"let d=f_d(&[f_state(&self.state)]);let mut mode=0;",
            f"f_save({op},&d,&[answer as u32,f_state(&self.state),self.resume.is_none() as u32,mode]);")
    s=change(s,"            run.keep();","            kept=1;run.keep();")
    s=wrap(s,"finished_children",0,"""let mut kept=0;let independent=match &self.state{State::Layout(f)=>f.independent,_=>false};
        let d=f_d(&[f_state(&self.state),independent as u32]);""","f_save(3,&d,&[kept]);")
    s=change(s,"        let resumed = saved","        tried=1;let resumed = saved")
    s=wrap(s,"resume",0,"let mut tried=0;let mut d=f_d(&[f_state(&self.state),f_kind(&self.state)]);",
        "d[2]=answer as u32;f_save(4,&d,&[tried,answer as u32]);")
    s=wrap(s,"allows_cold_inline_dispatch",0,"","f_save(5,&f_d(&[self.enable_fast as u32]),&[answer as u32]);")
    s=change(s,"        if !self.enable_fast {","        f_save(5,&f_d(&[self.enable_fast as u32]),&[self.enable_fast as u32]);if !self.enable_fast {")
    s=change(s,"            if !budget.charge(1) {","""            let d=f_d(&[1,budget.remaining,0]);
            if !budget.charge(1) {f_save(7,&d,&[0,0,1]);""")
    s=change(s,"            limit -= 1;","            limit -= 1;f_save(7,&d,&[1,limit,1]);")
    s=change(s,"        match &mut self.state {\n            State::Initial(..) | State::Pooled(_)","""        let d=f_d(&[f_state(&self.state),budget.remaining,(limit!=64) as u32]);
        match &mut self.state {
            State::Initial(..) | State::Pooled(_)""")
    s=change(s,"State::Layout(frame) => frame.step(ctx, parent, budget, limit),","State::Layout(frame) => {f_save(7,&d,&[2,limit,0]);frame.step(ctx,parent,budget,limit)},")
    s=change(s,"State::Intrinsic(frame) => Self::step_intrinsic(frame, ctx, budget, limit),","State::Intrinsic(frame) => {f_save(7,&d,&[3,limit,0]);Self::step_intrinsic(frame,ctx,budget,limit)},")
    return s
