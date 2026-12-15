type FrameReply=[u32;16];
fn fw(n:U)->u32{n.raw() as u32}
fn fo(n:Option<U>)->u32{fw(n.unwrap_or(Z))}
fn flag(n:Option<bool>)->u32{match n{None=>0,Some(false)=>1,Some(true)=>2}}
fn question_code(q:&QuestionKind)->u32{match q{QuestionKind::Layout(_)=>0,QuestionKind::Measure(_)=>1,QuestionKind::Intrinsic(_)=>2}}
fn qtag(q:&QuestionTag)->u32{match q{QuestionTag::Layout=>0,QuestionTag::Measure=>1,QuestionTag::Intrinsic=>2}}
fn phase_code(f:&MeasuredBlockFrame)->u32{
    match f.phase{
        Phase::Init=>0,Phase::Resume=>1,Phase::ResumeAnswer=>2,Phase::Children=>3,Phase::MaxMeasure=>4,
        Phase::NaturalWidth=>5,Phase::Inline=>6,Phase::Flow=>7,Phase::Intrinsic(_)=>8,Phase::AlignContent=>9,
        Phase::Position=>10,Phase::Publish=>11,Phase::Release=>12
    }
}
fn rule_code(r:BlockRule)->u32{
    use BlockRule::*;
    match r{
        RightToLeftPlacement=>1,RightToLeftOverflow=>2,AlignedBlockMargins=>3,InlineStaticPosition=>4,
        PlaceholderPhantomLine=>5,BlockStaticPositionOnLine=>6,BoxBeforeBlockPlace=>7,SpaceBeforePlaceTrails=>8,
        InlineFollowsContents=>9,InlineBeforePlaceKeepsIt=>10,PlaceOpensItsRun=>11,InlineInsideContents=>12,
        ContentsMakesNoPlace=>13,LastPlaceOpensItsRun=>14,PlaceAlignedAboutItsPoint=>15,
        SafeStartHeld=>16,CentredSpaceInContainingBlock=>17,StaticRectangleFromItsStart=>18,
        StaticPositionInContainingBlock=>19,Place(v)=>32+v as u32
    }
}
fn omitted_code(f:&MeasuredBlockFrame)->u32{
    #[cfg(debug_assertions)] {f.omitted.map_or(0,rule_code)}
    #[cfg(not(debug_assertions))] {let _=f;0}
}
fn initial_args(k:&QuestionKind)->[u32;6]{
    match k{
        QuestionKind::Intrinsic(i)=>[1,2,i.definite_block.is_some() as u32,fo(i.definite_block),
            i.ignore_preferred_inline_size as u32,i.ignore_inline_bounds as u32],
        _=>[1,question_code(k),0,0,0,0]
    }
}
fn base_args(d:Display,b:Baselines)->[u32;6]{
    [0,d as u32,b.first.is_some() as u32,fo(b.first),b.last.is_some() as u32,fo(b.last)]
}
fn basis_args(f:&MeasuredBlockFrame)->[u32;10]{
    let m=&f.metrics;
    let a=m.inner(0);let b=m.inner(1);let p=&f.space;
    [6,a.is_some() as u32,fo(a),b.is_some() as u32,fo(b),m.definite[1] as u32,p.percent_basis[1].is_some() as u32,
     fo(p.percent_basis[1]),p.fragmentainer.is_some() as u32,p.fragmentainer.map_or(0,|v|v.break_rules.0)]
}
fn position_args(f:&MeasuredBlockFrame,r:LayoutRect,s:&BoxStyle,mode:WritingMode,oof:bool)->[u32;7]{
    [7,mode as u32,s.position as u32,fw(r.width),fw(r.height),oof as u32,f.scroll_content().is_some() as u32]
}
fn overflow_args(f:&MeasuredBlockFrame,r:LayoutRect,p:LayoutPoint)->[u32;12]{
    let a=f.overflow;
    [8,fw(a.x),fw(a.y),fw(a.width),fw(a.height),fw(r.x),fw(r.y),fw(r.width),fw(r.height),fw(p.x),fw(p.y),f.scroll_content().is_some() as u32]
}
fn baseline_args(b:Baselines,a:Option<U>,z:Option<U>,y:U)->[u32;10]{
    [9,b.first.is_some() as u32,fo(b.first),b.last.is_some() as u32,fo(b.last),a.is_some() as u32,fo(a),z.is_some() as u32,fo(z),fw(y)]
}
fn admission(p:&ConstraintSpace,s:&BoxStyle)->[u32;7]{
    [10,p.fragmentainer.is_some() as u32,p.fragmentainer.map_or(0,|v|v.break_rules.0),
        p.fragmentainer.map_or(0,|v|fw(v.available_block)),p.incoming_break.is_some() as u32,s.display as u32,
        matches!(p.available[0],Available::Definite(_)) as u32]
}
fn init_args(f:&MeasuredBlockFrame,root:bool,len:usize,s:&BoxStyle,columns:bool)->[u32;17]{
    let p=&f.space;
    [11,root as u32,p.new_formatting_context as u32,columns as u32,separate(s) as u32,
        len as u32,f.own_text as u32,p.exclusions.is_some() as u32,fw(p.margin_strut.positive),
        fw(p.margin_strut.negative),fw(f.metrics.start.y),s.overflow[0] as u32,s.overflow[1] as u32,
        s.align_content as u32,qtag(&f.kind),omitted_code(f),f.extras.as_deref().is_some_and(|e|e.resume.is_some()) as u32]
}
fn leaf_args(f:&MeasuredBlockFrame,s:&BoxStyle,leaf:bool)->[u32;16]{
    let p=&f.space;
    [13,leaf as u32,f.own_text as u32,qtag(&f.kind),f.metrics.size[0].is_some() as u32,f.metrics.grows[0] as u32,
        matches!(p.available[0],Available::Definite(_)) as u32,p.exclusions.is_some() as u32,(s.size[0]==LengthValue::Auto) as u32,
        p.fixed[0].is_some() as u32,s.aspect_ratio.is_some() as u32,s.size[0].is_intrinsic_keyword() as u32,
        s.min_size[0].is_intrinsic_keyword() as u32,s.max_size[0].is_intrinsic_keyword() as u32,p.ignore_own_size[0] as u32,p.ignore_own_bounds[0] as u32]
}
fn end_args(f:&MeasuredBlockFrame,padding:U)->[u32;14]{
    let ex=f.extras.as_deref();
    [14,f.cursor.raw() as u32,(f.cursor.raw()>>32) as u32,f.separate as u32,f.metrics.can_collapse_end() as u32,
      f.cleared_end_margin as u32,f.adjoins as u32,fw(f.pending.positive),fw(f.pending.negative),ex.is_some() as u32,
      ex.map_or(0,|e|fw(e.float_bottom)),fw(f.metrics.start.y),f.scroll_content().is_some() as u32,fw(padding)]
}
fn open_args(f:&MeasuredBlockFrame,s:&BoxStyle)->[u32;7]{
    [20,qtag(&f.kind),s.position as u32,f.inline_place(s) as u32,f.follows.is_some() as u32,
        f.applies(BlockRule::PlaceOpensItsRun) as u32,f.inline.is_some() as u32]
}
fn oof_args(f:&MeasuredBlockFrame,w:Writing,aligned:bool)->[u32;14]{
    let width=f.metrics.inner(0);
    [24,w.mode as u32,w.direction as u32,aligned as u32,width.is_some() as u32,fo(width),fw(f.metrics.start.x),
        f.cursor.raw() as u32,(f.cursor.raw()>>32) as u32,f.adjoins as u32,fw(f.pending.positive),fw(f.pending.negative),
        f.justify.is_some() as u32,0]
}
fn advance_args(f:&MeasuredBlockFrame)->[u32;6]{
    let b=f.extras.as_deref().and_then(|ex|ex.bubbles.front());
    [25,phase_code(f),b.is_some() as u32,b.map_or(0,|b|b.index as u32),b.map_or(0,|b|b.fragment.out_of_flow.len() as u32),
       f.extras.as_deref().map_or(0,|ex|ex.refs.len() as u32)]
}
fn drop_args(f:&MeasuredBlockFrame)->[u32;7]{
    let e=f.extras.as_deref();
    [30,f.arena.is_some() as u32,e.is_some() as u32,e.map_or(0,|v|v.refs.len() as u32),e.is_some_and(|x|x.root.is_some()) as u32,
        e.is_some_and(|x|x.owned_exclusions.is_some()) as u32,f.lines.is_some() as u32]
}
