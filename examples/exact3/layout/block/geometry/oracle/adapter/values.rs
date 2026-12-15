// Each call carries the full Metrics value because a frame may change
// individual fields between queries. Operations 6, 7, 12 and 13 also
// lend the relevant style words, space and calc expressions.
type LbWords = [u32;21];
fn lb_base(tag:u32,x:u32,y:u32,m:&Metrics)->Vec<u8>{
    let w=|v:U|v.raw() as u32;
    let p=m.padding;
    let words=[tag,x,y,w(p.top),w(p.right),w(p.bottom),w(p.left),w(m.start.x),w(m.start.y),
        w(m.edges[0]),w(m.edges[1]),m.size[0].is_some() as u32,m.size[1].is_some() as u32,
        w(m.size[0].unwrap_or_default()),w(m.size[1].unwrap_or_default()),m.definite[0] as u32,
        m.definite[1] as u32,w(m.min[0]),w(m.min[1]),w(m.max[0]),w(m.max[1]),m.grows[0] as u32,m.grows[1] as u32];
    words.map(u32::to_le_bytes).as_flattened().to_vec()
}
fn lb_style_call(tag:u32,m:&Metrics,v:MinMaxSizes,s:&BoxStyle,sp:&ConstraintSpace,c:&CalcTable)->Vec<u8>{
    let mut row=lb_base(tag,v.min_content.raw() as u32,v.max_content.raw() as u32,m);
    row.extend(lb_metric_input(s,sp,c));
    row
}
fn lb_edge_call(tag:u32,s:&BoxStyle,b:Option<U>,c:&CalcTable)->Vec<u8>{
    let mut row=lb_base(tag,b.is_some() as u32,b.unwrap_or_default().raw() as u32,&Metrics::default());
    row.extend(lb_metric_input(s,&ConstraintSpace::default(),c));
    row
}
