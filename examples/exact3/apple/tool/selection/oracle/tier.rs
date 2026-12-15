// Keep the private stamp oracle independent of the K site mask. Only
// synthetic graph cases supply the accepted root column directly.
mod at_stamp {
    use std::collections::BTreeSet;
    use exact_plan::{Plan,NodesId};
    use exact_core_plan::ancestor_nodes;
    include!("at_descendants.in");
    pub fn walk(p:&Plan,ids:&[u32])->BTreeSet<u32>{
        vector_descendants(p,ids.iter().copied().collect())
    }
}

fn tier_record(p:&Plan, accepted:Option<&[u32]>) {
    if accepted.is_none() && p.nodes.len() < 60 { glyph_record(p); }
    let (rows,pool)=views::display(p);
    let (parents,boundaries)=views::vector_edges(p);
    let roots=accepted.map(|a|a.to_vec()).unwrap_or_else(||svg_roots(p));
    let (mask,promotions,needs)=if accepted.is_some() {
        let mask=at_stamp::walk(p,&roots);
        let v=exact_core_plan::tier2_text_promotions(p,&mask);
        let flag=!v.is_empty();
        (mask,v,flag)
    } else {
        (selection::vector_sites(p),selection::tier2_text_promotions(p),selection::needs_tier2_text(p))
    };
    let published:Vec<_>=promotions.iter().map(|v|(v.node,v.property,v.reason)).collect();
    println!("{}",json!({"display_rows":rows,"pool":hex(&pool),"sites":views::sites(p),
        "node_parents":parents,"boundaries":boundaries,"roots":roots,"mask":mask,
        "promotions":published,"needs":needs,"typed_roots":accepted.is_some()}));
}

fn tier_cases(bound:&Plan) {
    use exact_plan::{BindingsRow,NodesId,Code};
    include!("at_tier_inputs.in");
    svg_cases();
    for app in ["hello","notes","caltrain","tier2-text","shop"] {
        let plan=contract::compile_path(&exact_apple_tool::root().join(format!("apps/{app}/app.contract"))).unwrap();
        tier_record(&plan,None);
    }
    let svg=contract::compile("component App:\n  view:\n    column:\n      svg(width=30, height=30, viewBox=\"0 0 30 30\"):\n        circle(cx=15, cy=15, r=6, fill=\"#FF562A\")\n      text \"end\" text-wrap=\"balance\"\n").unwrap();
    tier_record(&svg,None);
    let mut p=bound.clone();
    let mut n=p.nodes.get(0).unwrap();
    n.parent=None;
    n.arm=None;
    n.node_type=1;
    n.handlers.len=0;
    n.bindings.start=0;
    n.bindings.len=2;
    let mut b=p.bindings.get(0).unwrap();
    b.kind=BindingKind::Style;
    let mut codes=vec![];
    for word in ["anywhere","auto","balance","justify","inline","other"] {
        let id=p.strings.len() as u32;
        p.strings.push(word);
        let offset=p.code.len() as u32;
        p.code.to_mut().push(2);
        p.code.to_mut().extend(id.to_le_bytes());
        p.code.to_mut().push(40);
        codes.push(Code{offset,len:6});
    }
    for id in [5,6,7,8,9,10,11,12,13,14,42,43,44,45,46,47,68,87,91,92,93,94,95,204] {
        let expr=codes[match id{87=>0,68=>3,204=>2,_=>5}];
        let rows=vec![BindingsRow{id:31,expr:codes[4],..b},BindingsRow{id,expr,..b}];
        *p.bindings.to_mut()=rows;
        *p.nodes.to_mut()=vec![n];
        tier_record(&p,None);
        tier_record(&p,Some(&[0]));
        p.bindings.to_mut()[1].kind=BindingKind::Prop;
        tier_record(&p,None);
    }
    // All nodes have their own binding range. Numbering is independent
    // of parent order. Marked and unmarked sites alternate on both paths.
    *p.bindings.to_mut()=vec![BindingsRow{id:204,expr:codes[2],..b};6];
    for order in [[None,Some(0),Some(1),None,Some(3),Some(4)],
                  [Some(1),Some(2),None,Some(4),Some(5),None]] {
        let nodes:Vec<_>=order.into_iter().enumerate().map(|(i,parent)|{
            let mut row=n;
            row.parent=parent.map(NodesId);
            row.bindings.start=i as u32;
            row.bindings.len=1;
            row
        }).collect();
        *p.nodes.to_mut()=nodes;
        for roots in [&[][..],&[0],&[1],&[2],&[3],&[4],&[5],&[0,3],&[1,4],&[1,1,5],&[2,5],&[0,1,2,3,4,5]] {
            tier_record(&p,Some(roots));
        }
    }
    glyph_cases(&mut p,&codes);
    *p.nodes.to_mut()=vec![];
    *p.bindings.to_mut()=vec![];
    tier_record(&p,Some(&[]));
    glyph_record(&p);
}
