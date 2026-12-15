pub(super) type In=[u32;32];
pub(super) type Out=[u32;16];
pub(super) fn packet(values:&[u32])->In{
    let mut a=[0;32];a[..values.len()].copy_from_slice(values);a
}
fn w(u:U)->u32{u.raw() as u32}
fn child_packet(s:&BoxStyle,p:&Paragraph,f:&MeasuredBlockFrame)->In{
    packet(&[3,s.display as u32,s.position as u32,s.float as u32,s.clear as u32,
        p.opener as u32,p.inline_met as u32,f.applies(BlockRule::InlineBeforePlaceKeepsIt) as u32,
        f.follows.is_some() as u32,f.inline_place(s) as u32,f.intrinsic() as u32])
}
fn init_row(f:&MeasuredBlockFrame,text:Option<NodeKey>)->In{
    packet(&[4,w(f.cursor()),f.adjoins as u32,w(sum(f.pending)),f.inline_run_index,f.intrinsic() as u32,text.is_some() as u32])
}
fn style_row(p:&Paragraph,t:&TextStyle,reuse:bool)->In{
    let n=p.styles.len();
    packet(&[5,n as u32,reuse as u32,(p.styles.first()==Some(t)) as u32,p.box_edges.contains_key(&0) as u32,
         (p.styles.last()==Some(t)) as u32,p.box_edges.contains_key(&(n-1)) as u32])
}
fn text_row(s:&str,at:usize,source:usize)->In{
    let mut a=packet(&[6,at as u32,s.len() as u32,source as u32]);
    for i in 0..3{a[4+i]=s.as_bytes().get(at+1024-i).copied().unwrap_or(0) as u32;}
    a
}
fn collect_row(s:&BoxStyle,f:&MeasuredBlockFrame,ctx:&StepContext<'_>,n:NodeKey,source:usize)->In{
    packet(&[7,s.display as u32,s.position as u32,s.float as u32,ctx.tree.has_measured_leaf(n) as u32,source as u32,
        f.intrinsic() as u32,logical::is_orthogonal(ctx.tree.style(ctx.node).writing,s.writing) as u32,
        (s.size[0]==LengthValue::Auto) as u32,s.leaf_sizing.is_replaced() as u32])
}
fn side_row(r:&mut In,at:usize,s:LayoutSides){r[at..at+4].copy_from_slice(&[w(s.top),w(s.right),w(s.bottom),w(s.left)]);}
fn shrink_row(parent:Writing,s:&BoxStyle,m:LayoutSides,mm:MinMaxSizes,offer:Available)->In{
    let (kind,value)=match offer{Available::Definite(v)=>(0,w(v)),Available::MinContent=>(1,0),Available::MaxContent=>(2,0)};
    let mut r=packet(&[8,parent.mode as u32,0,0,0,0,w(mm.min_content),w(mm.max_content),kind,value,logical::is_orthogonal(parent,s.writing) as u32]);
    side_row(&mut r,2,m);r
}
fn atomic_row(p:&Paragraph,parent:Writing,s:&BoxStyle,m:LayoutSides)->In{
    let mut r=packet(&[9,parent.mode as u32,0,0,0,0,0,0,0,s.display as u32,logical::is_orthogonal(parent,s.writing) as u32,
        (s.overflow==[Overflow::Visible;2]) as u32,0,0,0,0,p.has_varying_atomic as u32,p.source as u32]);
    side_row(&mut r,2,m);r
}
fn fragment_row(r:&mut In,size:LayoutSize,b:Baselines){
    r[6..9].copy_from_slice(&[1,w(size.width),w(size.height)]);
    r[12..16].copy_from_slice(&[b.first.is_some() as u32,w(b.first.unwrap_or(Z)),b.last.is_some() as u32,w(b.last.unwrap_or(Z))]);
}
fn box_row(p:&Paragraph,s:&BoxStyle,pad:LayoutSides,m:LayoutSides,index:Option<usize>)->In{
    let mut r=packet(&[10,index.is_some() as u32,s.writing.direction as u32]);
    side_row(&mut r,3,pad);side_row(&mut r,7,s.border);side_row(&mut r,11,m);
    if let Some(i)=index{
        r[15..18].copy_from_slice(&[i as u32,(p.styles[i].vertical_align==VerticalAlign::Baseline) as u32,p.styles.len() as u32]);
    }
    r
}
fn cull_parent(s:&BoxStyle,pad:LayoutSides,m:LayoutSides)->In{
    let mut r=packet(&[11,0,s.position as u32]);
    side_row(&mut r,3,pad);side_row(&mut r,7,s.border);side_row(&mut r,11,m);r
}
fn cull_child(ctx:&StepContext<'_>,n:NodeKey,child:NodeKey)->In{
    let s=ctx.tree.style(child);let t=ctx.tree.text_style(child);
    let edge=|v|match v{LengthValue::Auto=>(0,0),LengthValue::Px(px)=>(1,px.to_bits()),
        LengthValue::Percent(p)=>(2,p.to_bits()),_=>(3,0)};
    let (a,b)=edge(s.margin[3]);let (c,d)=edge(s.margin[1]);
    packet(&[11,1,s.display as u32,ctx.tree.has_measured_leaf(child) as u32,a,b,c,d,
        (t.font==ctx.tree.text_style(n).font) as u32,(t.vertical_align==VerticalAlign::Baseline) as u32])
}
fn phase(p:&Paragraph,f:&MeasuredBlockFrame)->In{
    packet(&[12,p.placing.is_some() as u32,p.emit.is_some() as u32,p.initialized as u32,p.configured as u32,p.styles.len() as u32,
        p.waiting as u32,p.preparing.is_some() as u32,p.min_filter.is_some() as u32,p.prepared.is_some() as u32,p.indexed as u32,f.rects().len() as u32])
}
fn cache_row(p:&Paragraph,_f:&MeasuredBlockFrame)->In{
    let mut a=packet(&[13,p.plain_cacheable as u32,p.styles.len() as u32,p.box_edges.len() as u32,p.vertical_calc.len() as u32,
        p.deferred.len() as u32,p.fragments.len() as u32,p.has_varying_atomic as u32]);
    #[cfg(debug_assertions)]
    {a[8]=_f.omitted_place().is_some() as u32;}
    a
}
fn float_row(run:[U;2],peak:U,committed:usize)->In{
    packet(&[14,w(run[0]),w(run[1]),w(peak),0,committed as u32])
}
fn float_node(run:[U;2],peak:U,at:usize,start:usize,end:usize,include:bool,s:&BoxStyle,dir:Direction,v:U)->In{
    packet(&[14,w(run[0]),w(run[1]),w(peak),1,0,at as u32,start as u32,end as u32,include as u32,
        s.clear as u32,dir as u32,s.float as u32,w(v)])
}
fn line_row(p:&Paragraph,f:&MeasuredBlockFrame,result:&Ready<Option<exact_text::lines::Line>>)->In{
    let mut row=packet(&[15,0,p.shaper.pending.len() as u32,p.replay as u32,p.deferred.len() as u32,p.deferred.front().map_or(0,|a|a.0 as u32),0,0,0,
        f.intrinsic() as u32,p.committed as u32]);
    match result{
        Ready::Pending=>(),
        Ready::Ready(None)=>row[1]=2,
        Ready::Ready(Some(l))=>{row[1]=1;row[6]=l.source.start as u32;row[7]=l.source.end as u32;row[8]=l.forced as u32;}
    }
    row
}
fn finish_row(p:&Paragraph,f:&MeasuredBlockFrame)->In{
    packet(&[16,f.intrinsic() as u32,p.min_pass as u32,w(p.intrinsic_width),w(f.intrinsics.min_content),w(f.intrinsics.max_content),
        p.committed as u32,p.inline_floats.len() as u32,0,p.has_varying_atomic as u32])
}
fn prepare_row(p:&Paragraph,f:&MeasuredBlockFrame)->In{
    let inner=f.metrics.inner(0);
    packet(&[17,f.has_content as u32,f.preceding_block as u32,
        p.styles[0].properties.as_ref().is_some_and(|p|p.indent!=TextIndent::default()) as u32,
        inner.is_some() as u32,w(inner.unwrap_or(Z)),matches!(f.space.available[0],Available::MinContent) as u32,
        f.intrinsic() as u32,p.min_pass as u32,0,0,0,1])
}
fn bands_row(p:&Paragraph,f:&MeasuredBlockFrame,has_balance:bool)->In{
    let o=f.origin();let settings=&p.prepared.as_ref().unwrap().settings;
    packet(&[18,w(o.x),w(o.y),w(p.start.x),w(p.start.y),f.shape_bands.is_some() as u32,w(settings.width),f.rects().len() as u32,
        has_balance as u32,f.intrinsic() as u32,(p.styles[0].text_wrap==TextWrap::Balance) as u32])
}
fn output_row(p:&Paragraph,f:&MeasuredBlockFrame,l:&exact_text::lines::Line,dir:Direction)->In{
    packet(&[19,dir as u32,w(p.prepared.as_ref().unwrap().settings.width),f.rects().len() as u32,w(l.block),w(l.height),
        0,0,w(l.origin),w(l.used),f.applies(BlockRule::PlaceholderPhantomLine) as u32,l.forced as u32,l.glyphs.len() as u32,
        l.atomics.len() as u32,l.atomics.iter().any(|a|p.fragments.contains_key(&a.node)) as u32,
        l.pieces.iter().any(|piece|piece.atomic.is_none()) as u32])
}
