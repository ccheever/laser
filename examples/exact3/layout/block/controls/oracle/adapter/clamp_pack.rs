fn limit_row(k:&QuestionKind,n:Option<NonZeroU32>)->[u32;4]{
    [11,ct_tag(k),ct_space(k).is_some_and(|s|s.fixed[1].is_some()) as u32,n.map_or(0,NonZeroU32::get)]
}
fn line_row(l:&Level,line:&LineRecord,limit:Option<LayoutUnit>,remaining:i64,mixed:MixedLine)->[u32;16]{
    [14,1,ct_raw(line.origin.y),ct_raw(line.height),limit.is_some() as u32,ct_optional(limit),l.at as u32,l.in_run as u32,l.past as u32,
        remaining as u32,(remaining>>32) as u32,l.end.is_some() as u32,ct_optional(l.end),line.glyphs.len() as u32,line.atomics.len() as u32,mix_tag(mixed)]
}
fn mix_tag(m:MixedLine)->u32{match m{MixedLine::Absent=>0,MixedLine::LeadingImage(_)=>1,MixedLine::Unmeasured=>2}}
fn pass_tag(p:&Pass)->u32{match p{Pass::Natural=>0,Pass::Searching(..)=>1,Pass::Ellipsis{..}=>2,Pass::Clamped(_)=>3}}
fn close_row(t:&dyn LayoutTree,done:&Level,stack:&[Level])->[u32;11]{
    let parent=stack.last();
    let end=parent.and_then(|p|p.end);
    let s=t.style(done.fragment.node);
    [15,stack.len() as u32,done.end.is_some() as u32,ct_optional(done.end),(s.min_size[1]==LengthValue::Auto) as u32,
        (s.max_size[1]==LengthValue::Auto) as u32,ct_raw(done.fragment.padding.bottom),ct_raw(done.fragment.border.bottom),
        end.is_some() as u32,ct_optional(end),parent.map_or(0,|p|ct_raw(p.entered))]
}
fn image_row(ctx:&StepContext<'_>,f:&Fragment,l:&LineRecord)->[u32;19]{
    let s=ctx.tree.style(f.node);let t=ctx.tree.text_style(f.node);
    let a=l.atomics.first();let first=f.children.get(0);
    [16,l.atomics.len() as u32,(f.node==ctx.node) as u32,f.children.len() as u32,
        a.zip(first).is_some_and(|(img,c)|ctx.arena.get(c.fragment).node==img.node) as u32,
        a.is_some_and(|img|ctx.tree.has_measured_leaf(img.node)) as u32,(s.writing==Writing::default()) as u32,t.text_align as u32,
        ct_raw(t.letter_spacing),s.overflow[0] as u32,s.overflow[1] as u32,a.is_some_and(|img|img.source.start==l.source.start) as u32,
        a.is_some_and(|img|img.bounds.x==l.origin.x) as u32,ct_raw(f.size.width),ct_raw(f.padding.right),ct_raw(f.border.right),
        ct_raw(l.inline_extent[1]),ct_raw(l.origin.x),ct_raw(l.used)]
}
fn glyph_row(ctx:&StepContext<'_>,room:LayoutUnit)->[u32;6]{
    let glyphs=ctx.shaping.first().and_then(|run|run.as_ref().ok()).map(|r|&*r.glyphs);
    let glyph=glyphs.and_then(|g|g.first());
    [17,ctx.shaping.len() as u32,glyphs.map_or(0,|g|g.len() as u32),glyph.map_or(0,|g|g.id as u32),glyph.map_or(0,|g|g.advance.to_bits()),ct_raw(room)]
}
fn finish_row(k:&QuestionKind,end:Option<LayoutUnit>,s:&Search,epoch:u64)->[u32;13]{
    let p=ct_space(k);let env=p.map_or(0,|p|p.env.0);
    [19,end.is_some() as u32,s.remaining as u32,(s.remaining>>32) as u32,mix_tag(s.mixed_line),ct_tag(k),
        match s.mixed_line{MixedLine::LeadingImage(v)=>ct_raw(v),_=>0},p.is_some_and(|p|p.exclusions.is_some()) as u32,
        p.is_some_and(|p|p.fragmentainer.is_some()) as u32,env as u32,(env>>32) as u32,epoch as u32,(epoch>>32) as u32]
}
fn apply_row(f:&Fragment,end:LayoutUnit,bounds:[LayoutUnit;2])->[u32;6]{
    [20,ct_raw(end),ct_raw(f.padding.bottom),ct_raw(f.border.bottom),ct_raw(bounds[0]),ct_raw(bounds[1])]
}
