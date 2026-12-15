fn lb_trim_input(tree:&dyn LayoutTree,key:NodeKey,req:[u32;3])->Vec<u8>{
    let info=tree.node_info(key);
    let s=info.style;
    let c=s.columns.as_deref();
    let header=[req[0],req[1],req[2],key.index,key.generation,info.children.len() as u32,
        s.display as u32,s.position as u32,s.float as u32,s.align_content as u32,s.clear as u32,
        c.and_then(|x|x.count).is_some() as u32,c.and_then(|x|x.width).is_some() as u32,
        matches!(s.leaf_sizing,LeafSizing::Replaced{..}) as u32,info.has_text as u32,info.has_leaf as u32];
    let mut row=header.map(u32::to_le_bytes).as_flattened().to_vec();
    row.extend(crate::geometry::lb_metric_input(s,&ConstraintSpace::default(),tree.calc_table()));
    row
}
