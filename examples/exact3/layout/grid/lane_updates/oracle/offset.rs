    let r=|x:LayoutUnit|i64::from(x.raw());
    emit(2,&[p.grid_axis as i64,r(p.geom.start[stack_axis]),stack_pos,m_before,m_after,grid_off,
        r(f_size.width),r(f_size.height),is_rel as i64,r(observed_delta.x),r(observed_delta.y),
        p.geom.basis[1].is_some() as i64,r(f_ov.x),r(f_ov.y),r(f_ov.width),r(f_ov.height),
        r(p.grid_inner),r(p.geom.edges[0])],
        &[outer_stack,r(offset.x),r(offset.y),flow_y,contained as i64]);
    emit(3,&[cs.display as i64,cs.position as i64,cs.order as i64,(cs.writing==Writing::default()) as i64,
        cs.columns.is_some() as i64,cinfo.has_text as i64,cinfo.deps.nan_lengths as i64,has_kids as i64,
        cinfo.has_leaf as i64,p.allow_block as i64,p.allow_flex as i64,p.allow_leaf as i64,
        non_scrolling_overflow(cs) as i64,cs.aspect_ratio.is_some() as i64,cs.is_scroll_container() as i64,
        cs.overflow[0] as i64,cs.overflow[1] as i64,cs.leaf_sizing.is_replaced() as i64,
        matches!(cs.leaf_sizing,LeafSizing::Block{..}) as i64,tree.text_style(ch).properties.is_some() as i64,
        (cinfo.has_leaf&&tree.leaf_source(ch).flatten().is_some_and(|src|src.natural_block_is_final())) as i64],
        &[if has_kids{1}else if is_leaf{2}else{3}]);
