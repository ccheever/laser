type Reply=[u32;32];
fn w(v:U)->u32{v.raw() as u32}
fn optional(v:Option<U>)->[u32;2]{[v.is_some() as u32,w(v.unwrap_or_default())]}
fn sides(v:LayoutSides)->[u32;4]{[v.top,v.right,v.bottom,v.left].map(w)}
fn cb(c:PositioningContainer)->[u32;6]{
    let r=c.padding_box;
    [w(r.x),w(r.y),w(r.width),w(r.height),c.writing.mode as u32,c.writing.direction as u32]
}
fn entry_input(op:u32,e:OutOfFlow,c:PositioningContainer)->[u32;71]{
    let mut a=[0;71];
    a[..6].copy_from_slice(&[op,w(e.static_position.x),w(e.static_position.y),e.static_writing.mode as u32,e.static_writing.direction as u32,e.static_rect.is_some() as u32]);
    if let Some(r)=e.static_rect {a[6..10].copy_from_slice(&[w(r.size.width),w(r.size.height),r.align[0] as u32,r.align[1] as u32]);}
    if let Some(containing)=e.containing_block {a[10]=1;a[11..17].copy_from_slice(&cb(containing));}
    a[17..23].copy_from_slice(&cb(c));
    a
}
fn bytes(words:&[u32])->Vec<u8>{words.iter().flat_map(|v|v.to_le_bytes()).collect()}
fn style_input(mut a:[u32;71],s:&BoxStyle,calc:&CalcTable)->Vec<u8>{
    a[27..33].copy_from_slice(&[s.inset_credit as u32,grid_tag(s.grid_item.justify_self),grid_tag(s.grid_item.align_self),s.align_self as u32,s.writing.direction as u32,s.leaf_sizing.is_replaced() as u32]);
    let inset=BoxStyle{padding:s.inset,..Default::default()};
    let sp=ConstraintSpace::default();
    let encoded=crate::geometry::lb_metric_input(&inset,&sp,&CalcTable::default());
    let mut input=bytes(&a[..51]);
    input.extend_from_slice(&encoded[140..220]);
    input.extend(crate::geometry::lb_metric_input(s,&sp,calc));
    input
}
fn new_input(e:OutOfFlow,c:PositioningContainer,cl:LayoutSides,s:&BoxStyle,calc:&CalcTable)->Vec<u8>{
    let mut a=entry_input(0,e,c);
    a[23..27].copy_from_slice(&sides(cl));
    style_input(a,s,calc)
}
fn step_input(b:&PositionedBox,style:&BoxStyle,answer:[u32;2])->Vec<u8>{
    let mut a=entry_input(1+b.stage as u32,b.entry,b.containing);
    let Available::Definite(available)=b.space.available[0] else{unreachable!()};
    a[23]=w(available);
    for (i,v) in b.insets.iter().enumerate(){a[33+i*2..35+i*2].copy_from_slice(&optional(*v));}
    a[41..45].copy_from_slice(&sides(b.margin));
    a[45..47].copy_from_slice(&answer);
    #[cfg(debug_assertions)] {a[47]=b.exporter_resolves as u32;}
    style_input(a,style,&CalcTable::default())
}
#[cfg(debug_assertions)]
fn seed_input(f:&super::MeasuredBlockFrame,e:OutOfFlow,c:PositioningContainer)->Vec<u8>{
    let mut a=entry_input(4,e,c);
    use super::BlockRule::*;
    a[48..51].copy_from_slice(&[CentredSpaceInContainingBlock,SafeStartHeld,StaticRectangleFromItsStart].map(|rule|f.applies(rule) as u32));
    bytes(&a)
}
fn intrinsic_input(b:&PositionedBox,ctx:&StepContext<'_>)->Vec<u8>{
    let node=b.entry.node;
    let d=ctx.tree.deps(node);
    let s=&b.space;
    let fixed=s.fixed[1];
    let mut out=bytes(&[8,s.writing.mode as u32,s.writing.direction as u32,w(s.percent_basis[0].unwrap()),w(s.percent_basis[1].unwrap()),
        s.fixed[0].is_some() as u32,fixed.is_some() as u32,fixed.is_some_and(|v|v.1.0) as u32,w(fixed.map(|v|v.0).unwrap_or_default()),ctx.tree.hints(node).node_flags as u32]);
    for n in d.percentage.into_iter().chain(d.calc){out.extend(n.to_le_bytes());}
    out
}
