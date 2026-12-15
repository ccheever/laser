type IWord=[u32;8];
fn i_word(d:&[u32])->IWord{let mut v=[0;8];v[..d.len()].copy_from_slice(d);v}
fn i_entry(kind:&QuestionKind,ctx:&StepContext<'_>,cold:&ColdContext<'_>,budget:&Budget)->IWord{
    #[cfg(debug_assertions)]
    let paths=budget.flex_paths.is_some();
    #[cfg(not(debug_assertions))]
    let paths=false;
    i_word(&[paths as u32,ctx.provisional.is_some() as u32,2,cold.is_declined(ctx.node) as u32,
        matches!(kind,QuestionKind::Layout(_)|QuestionKind::Measure(_)) as u32])
}
fn i_init(tree:&dyn LayoutTree,node:NodeKey,s:&BoxStyle,space:&ConstraintSpace,prev:Option<FragmentId>)->IWord{
    i_word(&[root_container_is_simple(tree,node,s) as u32,space.fragmentainer.is_some() as u32,
        space.exclusions.is_some() as u32,tree.children(node).len() as u32,prev.is_some() as u32,s.aspect_ratio.is_some() as u32])
}
fn i_post(ok:bool,transient:bool,depth:u8,space:&ConstraintSpace)->IWord{
    i_word(&[ok as u32,transient as u32,depth as u32,(space.available[0]==Available::MinContent) as u32,
        (space.available[1]==Available::MinContent) as u32])
}
