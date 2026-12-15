pub(super) fn probe_screen(g:f32,e:f32,l:f32,best:f32,tol:f32,screen:f32)->bool {
    let bar=if best>=0. {best} else {(best+tol).min(0.)};
    ruled_out(g,e,l,bar,screen)
}
pub(super) fn probe_lookup(g:&Geometry,id:usize,n:V,p:V)->[u32;9] {
    let [a,b,u,v]=g.edges()[id];
    let face=g.incident(n);
    [a,b,u,v,g.admits([a,b,u,v],n) as u32,face as u32,g.extent().to_bits(),
     super::clip::feature(g,face,p),g.support(n)]
}
pub(super) fn probe_reach(g:&Geometry)->f32{g.reach(g.centre)}
pub(super) fn probe_axis(l:f32,axis:V,k:usize,gap:f32,tol:f32)->(bool,V,f32){
    @SEPARATING@
    @SCORE@
    (@SHORT@,(@DIRECTIONS@)[k],edge_score(gap))
}
