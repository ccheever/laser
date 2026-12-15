fn gd_probe(mode:u32,depth:u8,tree:&dyn LayoutTree,node:NodeKey,info:&NodeInfo<'_>,
            env:EnvRevision,memos:&mut Pages<LeafMemo>)->Option<(i64,LayoutUnit)> {
    let mut state=[0u64;104];
    let mut input=gd_facts(tree,node,info);
    let mut len=32;
    loop {
        let action=k::gd_intrinsic_step(mode,depth.into(),&input[..len],&mut state).unwrap();
        let key=NodeKey{index:state[2] as u32,generation:state[3] as u32};
        match action {
            0=>return None,
            1=>return Some((state[2] as i64,LayoutUnit::from_raw(state[3] as i32))),
            2=>{
                let ch=tree.children(key)[state[4] as usize];
                input=gd_facts(tree,ch,&tree.node_info(ch));
                len=32;
            }
            3=>{
                let reply=tree.leaf_source(key).flatten().and_then(|src|
                    measure_leaf_cached(tree,key,src.as_ref(),env,[None,None],memos));
                let words=reply.map_or([0;3],|(a,b,_,_)|[1,a.raw() as u32,b.raw() as u32]);
                input[..3].copy_from_slice(&words);
                len=3;
            }
            _=>unreachable!(),
        }
    }
}

pub(super) fn upper_min_content_inline(tree:&dyn LayoutTree,node:NodeKey,env:EnvRevision,
    memos:&mut Pages<LeafMemo>,depth:u8)->Option<LayoutUnit> {
    gd_probe(0,depth,tree,node,&tree.node_info(node),env,memos).map(|(v,_)|LayoutUnit::from_raw(v as i32))
}
pub(super) fn exact_intrinsic_inline(tree:&dyn LayoutTree,node:NodeKey,env:EnvRevision,
    memos:&mut Pages<LeafMemo>,depth:u8)->Option<(LayoutUnit,LayoutUnit)> {
    gd_probe(1,depth,tree,node,&tree.node_info(node),env,memos).map(|(v,w)|(LayoutUnit::from_raw(v as i32),w))
}
pub(super) fn item_min_inline_upper(tree:&dyn LayoutTree,node:NodeKey,info:&NodeInfo<'_>,env:EnvRevision,
    memos:&mut Pages<LeafMemo>)->Option<i64> {
    gd_probe(2,MAX_MIN_PROBE_DEPTH,tree,node,info,env,memos).map(|(v,_)|v)
}
