let tree=ctx.tree;
let info=tree.node_info(node);
let s=info.style;
let kids=info.children;
let route=i_gate(3,&i_init(tree,node,s,space,cold.prev))[0];
if route==0{return None;}
if route==2{
    if let Some(id)=try_patch_prev_flex(node,s,space,key,&info,kids,cold.prev.unwrap(),provisional,ctx,cold,budget,depth){return Some(id);}
}
let mut allow=i_word(&[kids.len() as u32,budget.remaining,s.flex_direction as u32,validated as u32]);
let mut q=i_gate(4,&allow);
if q[0]==0{cold.mark_transient_decline();return None;}
if !validated{
    allow[4]=cold.has_builtin(Solver::Block) as u32;
    allow[5]=cold.has_builtin(Solver::Grid) as u32;
    allow[6]=cold.has_builtin_leaf() as u32;
    q=i_gate(4,&allow);
}
let a=q[1] as usize;
let (sole,visible,abs)=validate_flex_children(tree,ctx.arena,node,s,a,kids,cold.prev,depth,q[2] as u8,validated)?;
let route=i_gate(5,&i_word(&[visible as u32,abs as u32,s.position as u32,s.aspect_ratio.is_some() as u32]))[0];
if route==0{return None;}
let mark=cold.obs_mark();
let result=if route==1{
    solve_abs_only_flex(node,s,space,key,provisional,kids,abs,ctx,cold,budget,depth)
}else{
    let m=inline_metrics(tree,&info,s,space,kids,a,sole,abs)?;
    macro_rules! buf {($n:expr)=>{solve_simple_flex_buf::<$n>(node,space,key,provisional,ctx,cold,budget,depth,&m)}}
    match i_gate(6,&i_word(&[visible as u32]))[0]{
        2=>buf!(2),4=>buf!(4),8=>buf!(8),16=>buf!(16),
        0=>{
            let mut items=vec![SimpleItem::empty_view();visible];let mut ids=vec![None;visible];
            solve_simple_flex_items(node,space,key,provisional,ctx,cold,budget,depth,&m,&mut items,&mut ids)
        }
        _=>unreachable!()
    }
};
if i_gate(6,&i_word(&[visible as u32,result.is_some() as u32]))[1]!=0{cold.truncate_obs(mark);}
result
