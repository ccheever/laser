type Input=[u32;40];
type Output=[u32;32];
fn form(data:&[u32])->Input{
    let mut r=[0;40];r[..data.len()].copy_from_slice(data);r
}
fn w(x:U)->u32{x.raw() as u32}
fn point_words(p:LayoutPoint)->[u32;2]{[w(p.x),w(p.y)]}
fn side_words(v:LayoutSides)->[u32;4]{[w(v.top),w(v.right),w(v.bottom),w(v.left)]}
fn begin(f:&MeasuredBlockFrame,l:&Line,o:LayoutPoint,shift:U,placeholder:bool)->Input{
    let scroll=l.selection_extension.as_ref().map_or(Z,|e|e.1);
    let sum=f.cursor.raw();
    form(&[0,w(o.x),w(o.y),w(shift),l.empty_inline_line as u32,placeholder as u32,w(l.origin),w(l.block),
        w(l.height),w(l.baseline),w(l.used),w(l.scrollable_width),w(scroll),w(f.width),sum as u32,(sum>>32) as u32,
        f.adjoins as u32,f.has_content as u32,f.cleared_end_margin as u32])
}
fn static_input(s:&LineOutput,f:&MeasuredBlockFrame,ctx:&StepContext<'_>,node:NodeKey,at:LayoutPoint)->Input{
    let writing=ctx.tree.style(ctx.node).writing;
    let level=s.out_of_flow.get(&node);
    let inner=f.metrics.inner(0);
    form(&[1,w(s.offset.x),w(s.offset.y),w(s.line.block),w(s.line.origin),w(s.line.used),w(s.line.height),
        w(at.x),writing.direction as u32,s.direction as u32,ctx.tree.style(node).hypothetical_inline as u32,
        f.applies(BlockRule::InlineStaticPosition) as u32,f.applies(BlockRule::BoxBeforeBlockPlace) as u32,
        f.applies(BlockRule::BlockStaticPositionOnLine) as u32,level.is_some() as u32,level.copied().unwrap_or(0),
        w(f.metrics.start.x),inner.is_some() as u32,w(inner.unwrap_or(Z))])
}
fn overflow_input(s:&LineOutput,f:&MeasuredBlockFrame)->Input{
    form(&[9,w(s.offset.y),w(s.line.block),w(s.line.height),w(s.block_extent[0]),w(s.block_extent[1]),
        w(s.inline_extent[0]),w(s.inline_extent[1]),f.scroll_content().is_some() as u32,w(f.metrics.padding.bottom)])
}
fn cut_input(l:&LineRecord,from:U,to:U,dy:U)->Input{
    form(&[3,w(l.origin.x),w(l.origin.y),w(l.used),w(l.height),w(l.baseline),w(from),w(to),w(dy)])
}
fn glyph_input(s:&LineOutput,inline:U,baseline:U,edges:[U;2],shift:LayoutPoint)->Input{
    form(&[6,w(s.offset.x),w(s.offset.y),w(s.line.block),w(inline),w(baseline),w(edges[0]),w(edges[1]),w(shift.x),w(shift.y),w(s.block_extent[0]),w(s.block_extent[1])])
}
fn range_input(s:&LineOutput,p:LayoutPoint,shift:LayoutPoint)->Input{
    form(&[7,w(s.offset.x),w(s.offset.y),w(s.line.block),w(p.x),w(p.y),w(shift.x),w(shift.y)])
}
fn piece_input(s:&LineOutput,p:&PlacedInline,e:[U;2],shift:LayoutPoint,decoration:LayoutSides,border:LayoutSides)->Input{
    let hanging=s.line.hanging;
    let mut a=form(&[8,w(s.offset.x),w(s.offset.y),w(s.line.block),s.line.empty_inline_line as u32,s.placeholders as u32,
        w(p.inline),w(p.width),w(p.baseline),p.edges[0] as u32,p.edges[1] as u32,p.extent_of.is_some() as u32,
        p.atomic.is_some() as u32,w(p.atomic.map_or(Z,|v|v[0])),w(shift.x),w(shift.y),w(e[0]),w(e[1]),
        hanging.is_some() as u32,w(hanging.map_or(Z,|v|v[0])),w(hanging.map_or(Z,|v|v[1]))]);
    a[21..25].copy_from_slice(&side_words(decoration));a[25..29].copy_from_slice(&side_words(border));a
}
fn atomic_source(a:&mut Input,m:LayoutSides,size:LayoutSize){
    a[29..34].copy_from_slice(&[1,w(m.top),w(m.left),w(size.width),w(size.height)]);
}
fn overflow_words(r:LayoutRect)->[u32;4]{[w(r.x),w(r.y),w(r.width),w(r.height)]}
fn part_input(i:usize,j:usize,r:&LineRecord,dy:U)->Input{
    form(&[5,i as u32,j as u32,r.glyphs.len() as u32,r.text_ranges.len() as u32,r.atomics.len() as u32,w(dy)])
}
