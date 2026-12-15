fn lb_size(d:&mut Vec<u32>,s:LayoutSize){d.extend([s.width,s.height].map(|x|x.raw() as u32));}
fn lb_point_words(d:&mut Vec<u32>,p:LayoutPoint){d.extend([p.x,p.y].map(|x|x.raw() as u32));}
fn lb_rect_words(d:&mut Vec<u32>,r:LayoutRect){d.extend([r.x,r.y,r.width,r.height].map(|x|x.raw() as u32));}
fn lb_sides_words(d:&mut Vec<u32>,s:LayoutSides){d.extend([s.top,s.right,s.bottom,s.left].map(|x|x.raw() as u32));}
fn lb_writing_words(d:&mut Vec<u32>,w:Writing){d.extend([w.mode as u32,w.direction as u32]);}
fn lb_vertical_head(tag:u32,w:Writing,size:LayoutSize)->Vec<u32>{
    let mut d=vec![tag];
    lb_writing_words(&mut d,w);
    lb_size(&mut d,size);
    d
}
fn lb_forward_words(d:&mut Vec<u32>,o:&OutOfFlow){
    d.extend([o.node.index,o.node.generation]);
    lb_point_words(d,o.static_position);
    let cb=o.containing_block.unwrap_or_default();
    d.push(o.containing_block.is_some() as u32);
    lb_rect_words(d,cb.padding_box);
    lb_writing_words(d,cb.writing);
}
fn lb_flow_input(w:Writing,size:LayoutSize,children:&ChildList,pending:&alloc::collections::VecDeque<OutOfFlow>,
    arena:&FragmentArena,tree:&dyn LayoutTree)->(Vec<u32>,Vec<OutOfFlow>){
    let mut d=lb_vertical_head(1,w,size);
    let mut immutable=Vec::new();
    d.extend([pending.len() as u32,children.len() as u32,0]);
    for o in pending {
        lb_point_words(&mut d,o.static_position);
        d.push(o.static_rect.map(|r|r.size.width).unwrap_or_default().raw() as u32);
    }
    for child in children.iter(){
        let f=arena.get(child.fragment);
        let s=tree.style(f.node);
        lb_point_words(&mut d,child.offset);
        lb_size(&mut d,f.size);
        d.push(s.position as u32);
        lb_writing_words(&mut d,s.writing);
        d.extend(s.overflow.map(|x|x as u32));
        lb_sides_words(&mut d,s.border);
        lb_sides_words(&mut d,s.scrollbar_gutter);
        d.push(f.out_of_flow.len() as u32);
        for o in f.out_of_flow.iter(){
            immutable.push(*o);
            lb_forward_words(&mut d,o);
            d.push(tree.style(o.node).position as u32);
        }
    }
    d[7]=immutable.len() as u32;
    (d,immutable)
}
fn lb_overflow_input(w:Writing,s:&BoxStyle,size:LayoutSize,children:&ChildList,
    arena:&FragmentArena,tree:&dyn LayoutTree)->Vec<u32>{
    let mut d=lb_vertical_head(2,w,size);
    d.push(s.writing.mode as u32);
    d.extend(s.overflow.map(|x|x as u32));
    lb_sides_words(&mut d,s.border);
    lb_sides_words(&mut d,s.scrollbar_gutter);
    d.push(children.len() as u32);
    for child in children.iter(){
        let f=arena.get(child.fragment);
        let cs=tree.style(f.node);
        lb_point_words(&mut d,child.offset);
        lb_size(&mut d,f.size);
        lb_rect_words(&mut d,f.overflow);
        d.push(cs.writing.mode as u32);
        d.extend(cs.overflow.map(|x|x as u32));
        d.push(cs.position as u32);
    }
    d
}
