fn owner_row(s:&BoxStyle,has:bool)->[u32;10]{
    [7,has as u32,s.establishes_columns() as u32,s.display as u32,s.is_scroll_container() as u32,s.position as u32,
        matches!(s.inset[0],LengthValue::Px(_)) as u32,match s.inset[0]{LengthValue::Px(x)=>x.to_bits(),_=>0},
        ct_len(s.size[0]),ct_len(s.size[1])]
}
fn ancestor_row(t:&dyn LayoutTree,owner:NodeKey,n:NodeKey,s:&BoxStyle,shifted:bool,parent:Option<NodeKey>,
    base:Option<(NodeKey,AlignSelf)>,state:[u32;4],auto:bool)->[u32;23]{
    let probe=shifted&&Some(n)==parent;
    [8,shifted as u32,(Some(n)==parent) as u32,s.display as u32,s.position as u32,
        (probe&&t.children(n).first()==Some(&owner)) as u32,(probe&&t.text(n).is_empty()) as u32,
        (probe&&t.parent(n).is_some()) as u32,s.align_self as u32,base.is_some() as u32,base.is_some_and(|a|a.0==n) as u32,
        base.map_or(0,|a|a.1 as u32),s.flex_direction as u32,s.align_items as u32,state[0],s.establishes_columns() as u32,
        state[1],state[2],s.is_scroll_container() as u32,s.size[1].is_percentage() as u32,auto as u32,state[3],
        (s.leaf_sizing==LeafSizing::Button) as u32]
}
fn descend_row(b:&BoxStyle,start:&[u32],state:[u32;4],fixed_axes:u32)->[u32;10]{
    [9,state[0],start[2],state[1],start[1],start[4],b.position as u32,fixed_axes,state[3],state[2]]
}
fn label_row(t:&dyn LayoutTree,n:NodeKey,s:&BoxStyle,b:&BoxStyle,parent:Display,direct:bool,tier:bool,fixed:bool,
    compound:bool,fragmented:bool)->[u32;24]{
    [10,s.display as u32,(s.leaf_sizing==LeafSizing::Button) as u32,direct as u32,tier as u32,fixed as u32,
        compound as u32,fragmented as u32,b.display as u32,ct_len(s.size[0]),ct_len(s.size[1]),s.is_scroll_container() as u32,
        t.children(n).is_empty() as u32,(!t.text(n).is_empty()) as u32,s.position as u32,b.position as u32,
        matches!(s.inset[0],LengthValue::Px(_)) as u32,matches!(s.inset[3],LengthValue::Px(_)) as u32,
        crate::is_inline(s) as u32,parent as u32,b.is_scroll_container() as u32,b.size[1].is_percentage() as u32,
        t.paragraph_limit(n).is_some() as u32,s.establishes_columns() as u32]
}
