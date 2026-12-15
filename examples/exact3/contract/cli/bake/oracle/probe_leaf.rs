// Extract the Rust selection blocks from lower_style. Only lend the
// fields those blocks read, with a fixed result for node.children().
pub fn leaf_case(tag:u8, flags:u8) {
    use exact_kernel_style::FieldSizing;
    struct Style { field_sizing:FieldSizing }
    struct Node {node_type:NodeType, style:Style, count:usize}
    impl Node { fn children(&self)->Vec<u32>{vec![1;self.count]} }
    let node=Node{
        node_type:NodeType::from_wire(tag).unwrap_or(NodeType::View),
        style:Style { field_sizing:if flags&1!=0 {FieldSizing::Content} else {FieldSizing::Fixed} },
        count:usize::from(flags&2==0),
    };
    let dim=|flag| if flags&flag!=0 {LengthValue::Auto} else {LengthValue::Px(0.)};
    let mut size=[dim(4u8),dim(8u8)];
    LEAF_KIND
    CANVAS_DEFAULT
    let mut answer=vec![match leaf_sizing {
        LeafSizing::Intrinsic=>0,LeafSizing::BlockText=>1,
        LeafSizing::Replaced{ratio_from_host:true}=>2,_=>unreachable!()
    },0];
    let (w,h) = match size {
        [LengthValue::Px(w),LengthValue::Px(h)] if w!=0. || h!=0. => { answer[1]=1; (w,h) }
        _=>(0.,0.),
    };
    answer.extend(w.to_le_bytes());
    answer.extend(h.to_le_bytes());
    crate::vector("leaf",&[node.node_type as u8,flags&1,(flags>>1)&1,(flags>>2)&1,(flags>>3)&1],&answer);
}
