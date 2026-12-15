fn glyph_record(p:&Plan) {glyph_detail(p,None)}
fn glyph_detail(p:&Plan,reserve:Option<usize>) {
    let (rows,pool)=views::display(p);
    let (parents,boundaries)=views::vector_edges(p);
    let flags=[false,true].map(|tier|hex(&style_scope(p,tier)));
    println!("{}",json!({"glyph":flags,"reserve":reserve,"display_rows":rows,"pool":hex(&pool),
        "bindings":hex(&views::project(p).bindings),"sites":views::sites(p),
        "node_parents":parents,"boundaries":boundaries}));
}

fn glyph_cases(p:&mut Plan,codes:&[exact_plan::Code]) {
    use exact_plan::{BindingsRow,NodesId,Code};
    let b=p.bindings.get(0).unwrap();
    let n=p.nodes.get(0).unwrap();
    let dynamic=Code{offset:p.code.len() as u32,len:2};
    p.code.to_mut().extend([3,40]);
    // Parent, child, grandchild, sibling, unrelated tree and its child.
    for order in [[None,Some(0),Some(1),Some(0),None,Some(4)],
                  [Some(1),Some(2),None,Some(2),Some(5),None]] {
        for (site,svg) in [(1,6),(3,1),(1,1),(5,4),(0,3),(2,5)] {
            *p.nodes.to_mut()=order.into_iter().enumerate().map(|(i,parent)| {
                let mut row=n;
                row.parent=parent.map(NodesId);
                row.bindings.start=i as u32;
                row.bindings.len=1;
                row.node_type=if i==svg {NodeType::Svg as u8} else {1};
                row
            }).collect();
            for (id,expr) in [(204,codes[2]),(87,codes[0]),(68,codes[3]),(87,codes[1]),
                           (68,codes[1]),(68,dynamic),(87,dynamic),(69,dynamic),(86,dynamic)] {
                for (label,kind) in [(201,BindingKind::Style),(178,BindingKind::Style),
                                     (177,BindingKind::Style),(178,BindingKind::Prop)] {
                    let mut rows=vec![BindingsRow{id:label,kind:BindingKind::Style,expr:codes[1],..b};6];
                    rows[site]=BindingsRow{id,expr,kind,..b};
                    *p.bindings.to_mut()=rows;
                    glyph_record(p);
                }
            }
        }
    }
    // Four unrelated text nodes, with the possible promotion in the
    // second or third binding. On these inputs no SVG site is hidden.
    for lane in [1usize,2] {
        for total in 0..=3usize {
            let mut rows=vec![];
            let mut nodes=vec![];
            for i in 0..4 {
                let mut row=n;
                row.parent=None;
                row.node_type=1;
                row.bindings.start=rows.len() as u32;
                row.bindings.len=3;
                nodes.push(row);
                for j in 0..3 {
                    let (id,expr)=if j==lane && i<total {(204,codes[2])}
                        else if j==lane && i==3 && total==3 {(87,dynamic)}
                        else {(201,codes[1])};
                    rows.push(BindingsRow{id,expr,kind:BindingKind::Style,..b});
                }
            }
            *p.nodes.to_mut()=nodes;
            *p.bindings.to_mut()=rows;
            let count=exact_core_plan::tier2_text_promotions(p,&Default::default()).len();
            glyph_detail(p,Some(count*3));
        }
    }
    *p.nodes.to_mut()=vec![];
    *p.bindings.to_mut()=vec![];
    glyph_record(p);
}
