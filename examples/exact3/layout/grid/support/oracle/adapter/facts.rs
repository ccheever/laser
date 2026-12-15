// One synchronous API loan. No children are visited to prepare these words.
fn gd_facts(tree:&dyn LayoutTree, node:NodeKey, info:&NodeInfo<'_>)->[u32;32] {
    let s=info.style;
    let calc=tree.calc_table();
    let mut v=[0u32;32];
    let pad=resolve_nonneg_edges(&s.padding,None,calc);
    let margins=resolve_lengths(s.margin,[None;4],calc);
    let edges=box_edges(s,None,calc);
    let sizes=[s.size[0],s.min_size[0],s.max_size[0]];
    let flags=[
        s.writing!=Writing::default(),s.aspect_ratio.is_some(),
        [s.size[1],s.min_size[1],s.max_size[1]].iter().any(|&x|x!=LengthValue::Auto),
        s.columns.is_some(),info.has_text,info.deps.nan_lengths!=0,
        sizes.iter().chain(&s.padding).any(|x|x.reads_basis(calc)),pad.is_err(),
        info.has_leaf,s.leaf_sizing.is_replaced() || matches!(s.leaf_sizing,LeafSizing::Block{..})
            || tree.text_style(node).properties.is_some(),
        sizes.iter().any(|x|x.is_intrinsic_keyword()),s.flex_basis!=LengthValue::Auto,
        s.flex_item_keywords!=FlexItemKeywords::default(),s.flex_grow!=0. && s.flex_shrink==0.,
        s.margin.iter().any(|&x|x==LengthValue::Auto || x.reads_basis(calc)),margins.is_err(),
        s.gap[0].reads_basis(calc),s.min_size[0].is_zero_px(),edges.is_err(),
    ];
    let bits=flags.into_iter().enumerate().fold(0u32,|a,(i,f)|a|((f as u32)<<i));
    v[..10].copy_from_slice(&[node.index,node.generation,s.display as u32,s.position as u32,bits,
        info.children.len().try_into().unwrap(),s.flex_direction as u32,s.flex_wrap as u32,
        s.box_sizing as u32,s.gutter_extent(0).raw() as u32]);
    v[10..14].copy_from_slice(&pad.unwrap_or_default().map(|x|x.raw() as u32));
    let b=s.padding_edge_inset();
    v[14..18].copy_from_slice(&[b.top,b.right,b.bottom,b.left].map(|x|x.raw() as u32));
    for (i,length) in [s.min_size[0],s.max_size[0],s.size[0],s.gap[0],s.flex_basis].into_iter().enumerate() {
        let j=18+2*i;
        v[j..j+2].copy_from_slice(&gd_length(length,None,calc));
    }
    let m=margins.unwrap_or_default();
    v[28]=m[3].unwrap_or_default().raw() as u32;
    v[29]=m[1].unwrap_or_default().raw() as u32;
    v[30]=edges.unwrap_or_default()[0].raw() as u32;
    v[31]=s.overflow[0] as u32;
    v
}
