let q=i_gate(1,&i_word(&[display as u32,cold.is_declined(child) as u32,depth as u32]));
if q[0]==0{return None;}
if q[0]==1{
    let saved=core::mem::replace(&mut cold.prev,child_prev);
    let mark=cold.obs_mark();
    let res=solve_simple_flex(child,child_space,None,provisional,ctx,cold,budget,q[1] as u8,validated);
    cold.prev=saved;
    let transient=cold.take_transient_decline();
    let post=i_gate(2,&i_post(res.is_some(),transient,depth,child_space));
    if post[0]!=0{cold.truncate_obs(mark);}
    if post[2]!=0{cold.mark_declined(child);}
    if post[1]!=0{cold.mark_transient_decline();}
    return res;
}
let solver=match q[0]{2=>Solver::Block,3=>Solver::Grid,_=>unreachable!()};
let c=StepContext{tree:ctx.tree,arena:ctx.arena,node:child,prior:None,key:None,child:None,child_proof:None,
    provisional,shaping:&[],inline_cache:None};
match cold.try_answer(solver,&QuestionKind::Layout(*child_space),&c,child_prev,budget)?{
    Ok(FrameAnswer::Layout(id))=>Some(id),_=>None
}
