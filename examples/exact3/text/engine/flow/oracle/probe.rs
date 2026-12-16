#[test]
fn te_record_flow() {
    use crate::items::{Items, ItemKind};
    use exact_layout::{Direction, NodeKey, LayoutUnit, TextStyle};
    let mut items = Items::plain("a😀");
    let styles = [TextStyle::default()];
    let mut trace = Vec::new();
    for paint_only in [false, true] {
        let node = NodeKey { index: 7, generation: 31 };
        items.push(ItemKind::InlineBoxStart {
            node, direction: Direction::Ltr, continuation: false,
            padding_start: LayoutUnit::ZERO, border_start: LayoutUnit::ZERO,
            margin_start: LayoutUnit::ZERO, vertical_align: Default::default(), paint_only,
        }, 5..5, 0);
        let mut twin = items.clone();
        for branch in [&mut items, &mut twin] {
            let before = branch.items().len();
            branch.push(ItemKind::InlineBoxEnd {
                node, padding_end: LayoutUnit::ZERO, border_end: LayoutUnit::ZERO,
                margin_end: LayoutUnit::ZERO,
            }, 9..9, 0);
            trace.push(branch.items().len() - before);
            trace.push(branch.utf16_offset(branch.text().len()).unwrap());
            let f = crate::whitespace::phase_one(branch, &styles);
            trace.push(f.styles_valid(&styles) as usize);
            trace.push(f.styles_valid(&[]) as usize);
            for (i, c) in f.cells.iter().enumerate() {
                trace.extend([c.byte(), c.ch() as usize, f.source_start(i), f.source_end(i),
                              c.is_undecorated_empty() as usize, f.cell_kind(i).glyphless_interval() as usize]);
            }
        }
        assert_eq!(items.items(), twin.items());
    }
    use crate::items as audit_items;
    let styles=[TextStyle::default(),
                TextStyle {white_space:exact_layout::WhiteSpace::PreLine,..Default::default()}];
    for input in audit_cases!(audit_items) {
        trace.extend([input.text().len(),input.items().len()]);
        trace.extend(input.text().bytes().map(usize::from));
        for row in input.items() {
            trace.extend([row.bytes.start,row.bytes.end,row.source.start,row.source.end,row.style]);
        }
        let output=crate::whitespace::phase_one(&input,&styles);
        trace.push(output.cells.len());
        for (i,c) in output.cells.iter().enumerate() {
            trace.extend([c.byte(),c.ch() as usize,output.source_start(i),output.source_end(i),
                          c.is_undecorated_empty() as usize,output.style(i)]);
        }
    }
    // Materialize a multi-page identity prefix, then copy, edit and
    // clone the fully mapped result. Neither copy may change the original.
    let mut graph=crate::items::Flow::default();
    for _ in 0..257 {
        let at=graph.text.len();
        graph.push_raw('😀',at..at+4,0,ItemKind::Text);
    }
    graph.push_raw('x',100..3,1,ItemKind::Text);
    graph.push_raw('y',u32::MAX as usize..0,0,ItemKind::Text);
    let mut copy=graph.clone();
    assert_eq!(graph,copy);
    copy.push_copied_cell(&graph,257);
    assert_ne!(graph,copy);
    for f in [&graph,&copy] {
        trace.extend([f.cells.len(),f.styles_valid(&styles) as usize,f.styles_valid(&styles[..1]) as usize]);
        for i in [0,127,128,256,257,258,f.cells.len()-1] {
            trace.extend([f.source_start(i),f.source_end(i),f.style(i)]);
        }
    }
    println!("FLOW_TRACE {trace:?}");
}
