from geo import wrap
from rules import change

def section(text,name):
    i=text.index("fn "+name+"(")
    j=text.index("\n}",i)+2
    return text[:i],text[i:j],text[j:]

def wire(body,replace,base):
    body+="\n"+(base/"adapter/gate.rs").read_text()
    if replace:
        body+="\n"+(base/"adapter/dispatch.rs").read_text()
    name="try_answer_simple_flex"
    if replace:
        body=replace(body,name,"""
let mut d=i_entry(kind,ctx,cold,budget);
let mut q=i_gate(0,&d);
if q[0]==2{
    d[2]=cold.has_builtin(Solver::Flex) as u32;
    q=i_gate(0,&d);
}
if q[0]==0{return None;}
let (QuestionKind::Layout(space)|QuestionKind::Measure(space))=kind else{unreachable!()};
let id=solve_simple_flex(ctx.node,space,ctx.key,ctx.provisional,ctx,cold,budget,q[1] as u8,false)?;
Some(Ok(FrameAnswer::Layout(id)))""")
    else:
        a,s,b=section(body,name)
        s=change(s,"!cold.has_builtin(Solver::Flex)","!{let x=cold.has_builtin(Solver::Flex);d[2]=x as u32;x}")
        s=change(s,"let id = solve_simple_flex(","q=[1,MAX_INLINE_DEPTH as u32,0,0];let id = solve_simple_flex(")
        body=a+wrap(s,name,0,"let mut d=i_entry(kind,ctx,cold,budget);let mut q=[0;4];","save_i(0,&d,&q);")+b
    name="solve_child_container"
    if replace:
        body=replace(body,name,(base/"adapter/child.rs").read_text())
    else:
        a,s,b=section(body,name)
        s=change(s,"        let saved =","        q[0]=1;q[1]=(depth-1) as u32;let saved =")
        s=change(s,"let transient = cold.take_transient_decline();","let transient = cold.take_transient_decline();let mut post=[res.is_none() as u32,0,0,0];")
        s=change(s,"cold.mark_declined(child);","post[2]=1;cold.mark_declined(child);")
        s=change(s,"cold.mark_transient_decline();","post[1]=1;cold.mark_transient_decline();")
        s=change(s,"        res\n","        save_i(2,&i_post(res.is_some(),transient,depth,child_space),&post);res\n")
        s=change(s,"        let child_ctx =", "        q[0]=match solver{Solver::Block=>2,Solver::Grid=>3,_=>unreachable!()};let child_ctx =")
        body=a+wrap(s,name,0,"let d=i_word(&[display as u32,cold.is_declined(child) as u32,depth as u32]);let mut q=[0;4];","save_i(1,&d,&q);")+b
    name="solve_simple_flex"
    if replace:
        body=replace(body,name,(base/"adapter/root.rs").read_text())
    else:
        a,s,b=section(body,name)
        s=change(s,"    if let Some(pf) = cold.prev {","    route=1;if let Some(pf) = cold.prev {")
        s=change(s,"            if let Some(id) = try_patch_prev_flex(","            route=2;if let Some(id) = try_patch_prev_flex(")
        s=change(s,"    let needed =","""    let mut allow=i_word(&[kids.len() as u32,budget.remaining,s.flex_direction as u32,validated as u32]);
    let needed =""")
        s=change(s,"        cold.mark_transient_decline();","        save_i(4,&allow,&[0;4]);cold.mark_transient_decline();")
        for j,call in enumerate(["cold.has_builtin(Solver::Block)","cold.has_builtin(Solver::Grid)","cold.has_builtin_leaf()"]):
            s=change(s,call,"{let v="+call+";allow["+str(4+j)+"]=v as u32;v}")
        s=change(s,"    let (mut sole_flex,", "    save_i(4,&allow,&[1,a as u32,allowed as u32,0]);let (mut sole_flex,")
        s=change(s,"    if visible_kids == 0 {","""    let path=i_word(&[visible_kids as u32,abs_count as u32,s.position as u32,s.aspect_ratio.is_some() as u32]);
    if visible_kids == 0 {""")
        s=change(s,"            let obs_mark =","            save_i(5,&path,&[1,0,0,0]);let obs_mark =")
        s=change(s,"            return res;", "            save_i(6,&i_word(&[0,res.is_some() as u32]),&[0,res.is_none() as u32,0,0]);return res;")
        s=change(s,"        return None;\n    }\n    if s.aspect_ratio.is_some() {","""        save_i(5,&path,&[0;4]);return None;
    }
    if s.aspect_ratio.is_some() {
        save_i(5,&path,&[0;4]);""")
        s=change(s,"    let metrics=inline_metrics", "    save_i(5,&path,&[2,0,0,0]);let metrics=inline_metrics")
        s=change(s,"    macro_rules! run_buf {","    let mut capacity=0;macro_rules! run_buf {")
        s=change(s,"            solve_simple_flex_buf::<$n>(", "            {capacity=$n as u32;solve_simple_flex_buf::<$n>(")
        s=change(s,"                &metrics,\n            )\n        };","                &metrics,\n            )}\n        };")
        s=change(s,"    res\n}", "    save_i(6,&i_word(&[visible_kids as u32,res.is_some() as u32]),&[capacity,res.is_none() as u32,0,0]);res\n}")
        body=a+wrap(s,name,0,"let d=i_init(ctx.tree,node,ctx.tree.style(node),space,cold.prev);let mut route=0;","save_i(3,&d,&[route,0,0,0]);")+b
    return body
