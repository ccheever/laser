use super::*;

type Reply=[u32;32];
type FramePacket=[u32;65];
fn unit_word(x:U)->u32{x.raw() as u32}
fn p_sides(s:LayoutSides)->[u32;4]{[s.top,s.right,s.bottom,s.left].map(unit_word)}
fn p_rect(s:LayoutRect)->[u32;4]{[s.x,s.y,s.width,s.height].map(unit_word)}
fn p_cb(c:PositioningContainer)->[u32;6]{
    let mut r=[0;6];
    r[..4].copy_from_slice(&p_rect(c.padding_box));
    r[4]=c.writing.mode as u32;r[5]=c.writing.direction as u32;r
}
fn wide(x:i64)->[u32;2]{[x as u32,(x>>32) as u32]}
fn frame_words(tag:u32,f:&MeasuredBlockFrame,s:&BoxStyle)->FramePacket{
    let mut a=[0;65];
    let m=&f.metrics;
    let w=unit_word;
    a[..23].copy_from_slice(&[tag,w(f.width),w(f.height),w(m.padding.top),w(m.padding.right),w(m.padding.bottom),w(m.padding.left),w(m.start.x),w(m.start.y),
        w(m.edges[0]),w(m.edges[1]),m.size[0].is_some() as u32,m.size[1].is_some() as u32,
        w(m.size[0].unwrap_or_default()),w(m.size[1].unwrap_or_default()),m.definite[0] as u32,
        m.definite[1] as u32,w(m.min[0]),w(m.min[1]),w(m.lp_max()[0]),w(m.lp_max()[1]),m.grows[0] as u32,m.grows[1] as u32]);
    a[40]=s.display as u32;a[41..45].copy_from_slice(&p_sides(s.border));
    a[45]=s.writing.mode as u32;a[46]=s.writing.direction as u32;
    a[57..61].copy_from_slice(&p_sides(s.scrollbar_gutter));
    a[61..65].copy_from_slice(&[s.overflow[0] as u32,s.overflow[1] as u32,s.box_sizing as u32,s.aspect_ratio_content_box as u32]);
    a
}
fn position_args(f:&MeasuredBlockFrame,ctx:&StepContext<'_>)->FramePacket{
    let mut a=[0;65];a[0]=5;
    if let Some(ex)=f.extras.as_deref(){
        if ex.position.is_some(){a[23]=1;}
        else if let Some(e)=ex.pending_oof.front(){
            let s=ctx.tree.style(ctx.node);
            a=frame_words(5,f,s);
            a[24..32].copy_from_slice(&[1,e.containing_block.is_some() as u32,f.space.layout_root as u32,ctx.tree.parent(ctx.node).is_some() as u32,
                s.position as u32,ctx.tree.style(e.node).position as u32,f.column_content() as u32,f.export_all_oof as u32]);
            a[34..38].copy_from_slice(&p_sides(s.absolute_clearance));
            a[38]=f.applies(BlockRule::StaticPositionInContainingBlock) as u32;
        }
    }
    a
}
fn publish_args(f:&MeasuredBlockFrame,s:&BoxStyle)->FramePacket{
    let mut a=frame_words(6,f,s);
    let w=unit_word;
    a[23..29].copy_from_slice(&[f.intrinsic() as u32,f.lines.is_some() as u32,0,f.separate as u32,f.has_content as u32,f.cleared_end_margin as u32]);
    a[29..31].copy_from_slice(&wide(f.cursor.raw()));
    a[31..40].copy_from_slice(&[w(f.leading.positive),w(f.leading.negative),w(f.pending.positive),w(f.pending.negative),f.measured as u32,
        f.space.bfc_offset.is_some() as u32,w(f.space.bfc_offset.unwrap_or_default().y),w(f.resolved_leading),
        f.extras.as_deref().is_some_and(|e|!e.refs.is_empty()) as u32]);
    a[47]=f.applies(BlockRule::RightToLeftOverflow) as u32;
    if let Some(scroll)=f.scroll_content(){
        a[48]=1;
        for (i,x) in scroll.lp_bounds().into_iter().enumerate(){a[49+2*i..51+2*i].copy_from_slice(&wide(x));}
    }
    a
}
fn vertical_args(ctx:&StepContext<'_>,entry:Option<(OutOfFlow,&Fragment,LayoutPoint)>)->[u32;37]{
    let mut a=[0;37];a[0]=7;a[17]=ctx.tree.style(ctx.node).writing.mode as u32;
    if let Some((e,f,point))=entry{
        let w=unit_word;
        a[1..3].copy_from_slice(&[w(e.static_position.x),w(e.static_position.y)]);
        if let Some(c)=e.containing_block{a[10]=1;a[11..17].copy_from_slice(&p_cb(c));}
        let s=ctx.tree.style(f.node);
        a[18..21].copy_from_slice(&[1,s.writing.mode as u32,s.writing.direction as u32]);
        a[21..25].copy_from_slice(&p_sides(s.border));
        a[25..29].copy_from_slice(&p_sides(s.scrollbar_gutter));
        a[29..37].copy_from_slice(&[s.overflow[0] as u32,s.overflow[1] as u32,s.position as u32,ctx.tree.style(e.node).position as u32,
            w(point.x),w(point.y),w(f.size.width),w(f.size.height)]);
    }
    a
}
