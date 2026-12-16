fn anonymous_style(style: &BoxStyle) -> Box<BoxStyle> {
    let mut fields=[0;3];
    assert!(tree_k::la_tree_anonymous_fields(style.writing.mode as u32,
        style.writing.direction as u32,&mut fields).unwrap());
    // Decode the K selectors into Rust enums for the borrowed OnceCell.
    use Display::*;
    let display=[Inline,None,Block,FlowRoot,InlineBlock,Flex,InlineFlex,Grid,InlineGrid,
        GridLanes,InlineGridLanes,Table,TableRow,TableCell,Contents][fields[0] as usize];
    let mode=[WritingMode::HorizontalTb,WritingMode::VerticalRl,WritingMode::VerticalLr,
        WritingMode::SidewaysRl,WritingMode::SidewaysLr][fields[1] as usize];
    let direction=[Direction::Ltr,Direction::Rtl][fields[2] as usize];
    Box::new(BoxStyle{display,writing:Writing{mode,direction},..BoxStyle::default()})
}
