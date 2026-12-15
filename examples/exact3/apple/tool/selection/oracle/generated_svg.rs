// A root is not a record node. Test the last two representable counts
// and the first refusal without expanding millions of bytes into K text.
fn generated_svg(mut p: Plan) -> usize {
    use exact_plan::NodesId;
    let mut root=p.nodes.get(0).unwrap();
    root.node_type=NodeType::Svg as u8;
    root.parent=None;
    root.arm=None;
    root.bindings.start=0;
    root.bindings.len=0;
    root.handlers.start=0;
    root.handlers.len=0;
    root.surface=None;
    p.regions.clear();
    p.bindings.to_mut().clear();
    let mut group=root;
    group.node_type=NodeType::SvgGroup as u8;
    group.parent=Some(NodesId(0));
    for n in [65534,65535,65536] {
        *p.nodes.to_mut()=vec![group;n+1];
        p.nodes.to_mut()[0]=root;
        let (accepted,refused)=exact_vector::lower::lower_plan(&p,None);
        let ids:Vec<_>=accepted.iter().map(|r|r.site).collect();
        assert_eq!(ids,if n<=65535 {vec![0]} else {vec![]});
        assert_eq!(refused.is_empty(),n<=65535);
        let v=views::project(&p);
        let mut edges=vec![0;3*(n+1)];
        let mut offsets=vec![0;n+2];
        let mut children=vec![0;n+1];
        let mut roots=vec![u32::MAX;n+1];
        let mut tmp=vec![0;n+1];
        let count=k::at_selection_svg_roots(&v.nodes,&v.bindings,&v.derives,&p.code,
            &v.spans,&v.text,&views::theme_rows(&p),&[],&mut edges,&mut offsets,
            &mut children,&mut roots,&mut tmp,&mut [],&mut [],&mut []).unwrap();
        assert_eq!(count as usize,ids.len());
        assert_eq!(&roots[..ids.len()],ids);
    }
    3
}
