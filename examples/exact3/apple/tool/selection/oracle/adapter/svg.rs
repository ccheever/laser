pub(crate) fn svg_roots(plan:&exact_plan::Plan)->Vec<u32>{
    let v=at_views::project(plan);
    let theme=at_views::theme_rows(plan);
    let regions:Vec<_>=plan.regions.iter().map(|r|r.parent.map_or(u32::MAX,|id|id.0)).collect();
    let n=plan.nodes.len();
    let mut edges=vec![0;n*3];
    let mut offsets=vec![0;n+1];
    let mut children=vec![0;n];
    let mut roots=vec![0;n];
    let mut tmp=vec![0;n];
    let (mut a,mut b,mut tape)=(Vec::new(),Vec::new(),Vec::new());
    loop {
        let count=crate::at_bridge::at_selection_svg_roots(&v.nodes,&v.bindings,&v.derives,
            &plan.code,&v.spans,&v.text,&theme,&regions,&mut edges,&mut offsets,&mut children,
            &mut roots,&mut tmp,&mut a,&mut b,&mut tape).expect("K SVG admission");
        match count {
            u32::MAX=>panic!("invalid SVG tree projection"),
            0xffff_fffe=>{
                let need=a.len().checked_mul(2).unwrap().max(64);
                a.resize(need,0);
                b.resize(need,0);
                tape.resize(need,0);
            }
            _=>{
                assert!(count as usize<=n);
                roots.truncate(count as usize);
                return roots;
            }
        }
    }
}
