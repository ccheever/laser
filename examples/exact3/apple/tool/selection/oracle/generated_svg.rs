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
    let seed=p.bindings.get(0).unwrap();
    p.bindings.to_mut().clear();
    let mut group=root;
    group.node_type=NodeType::SvgGroup as u8;
    group.parent=Some(NodesId(0));
    for paint in [false,true] {
      for limit in [65534,65535,65536] {
        // Two distinct paint slots per group keep the count of
        // geometry records well below its independent ceiling.
        let n=if paint {(limit+1)/2} else {limit};
        *p.nodes.to_mut()=vec![group;n+1];
        p.nodes.to_mut()[0]=root;
        if paint {
            let expr=exact_plan::Code{offset:p.code.len() as u32,len:2};
            p.code.to_mut().extend([3,40]);
            *p.bindings.to_mut()=(0..limit).map(|j|exact_plan::BindingsRow{
                kind:exact_plan::BindingKind::Style,id:97+(j%2) as u16,expr,written:true,..seed
            }).collect();
            for (j,row) in p.nodes.to_mut()[1..].iter_mut().enumerate() {
                row.bindings.start=(2*j) as u32;
                row.bindings.len=(limit-2*j).min(2) as u32;
            }
        }
        let (accepted,refused)=exact_vector::lower::lower_plan(&p,None);
        let ids:Vec<_>=accepted.iter().map(|r|r.site).collect();
        assert_eq!(ids,if limit<=65535 {vec![0]} else {vec![]});
        assert_eq!(refused.is_empty(),limit<=65535);
        if paint && limit<=65535 {
            assert_eq!(accepted[0].record.rows.len(),limit);
        }
        if limit>65535 {
            assert_eq!(refused.len(),1);
            assert_eq!(refused[0].what,if paint {"svg has more than 65535 dynamic paint rows"}
                else {"svg has more than 65535 nodes"});
        }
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
    }
    6
}
