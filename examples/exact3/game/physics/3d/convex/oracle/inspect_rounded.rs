pub(super) fn probe_simplex(pts:&[Witness])->(Witness,Vec<Witness>) {
    let mut s=Simplex{count:pts.len(),..Default::default()};
    for (i,p) in pts.iter().enumerate(){s.v[i]=Support{a:p.a,b:p.b,ids:p.feature};}
    let convert=|p:Support|Witness{a:p.a,b:p.b,feature:p.ids};
    match s.reduce(){
        Some(h)=>(convert(h),s.v[..s.count].iter().copied().map(convert).collect()),
        None=>(Witness::default(),Vec::new())
    }
}
pub(super) fn probe_span(seg:[V;2],r:f32,b:&Geometry,p:Patch)->Patch{face_span(seg,r,b,p)}
pub(super) fn probe_flip(p:Patch)->Patch{p.flip()}
pub(super) fn probe_better(separation:f32,best:f32,q:V,extreme:V,n:V)->bool{
    @BETTER@
}
pub(super) fn probe_seen(pts:&[Witness],w:Witness)->bool{
    let mut simplex=Simplex{count:pts.len(),..Default::default()};
    let support=|w:Witness|Support{a:w.a,b:w.b,ids:w.feature};
    for (i,p) in pts.iter().enumerate(){simplex.v[i]=support(*p);}
    let next=support(w);
    @SEEN@
}
