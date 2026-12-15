#[derive(Default)]
struct TestIndex;
impl Index for TestIndex{
    fn read(_: &TriMesh3D)->Option<Self>{Some(Self)}
    fn clusters(&self,_:[[f64;2];2],mut visit:impl FnMut(usize)){
        for j in [3,1,0,1,2,4,0,9,2]{visit(j);}
    }
}
pub(crate) fn window_for_k(a:Proxy,b:Proxy,low:bool,active:bool,at:(usize,usize),w:&mut Vec<u32>){
    use step::Walk;
    let pair=Pair{low:a.id,high:b.id};
    let mut d=Derived::default();
    let mut f=Fields::<TestIndex>::default();
    f.grids=vec![Some(TestIndex)];
    f.indexed=true;
    let extra=if low{boundary::key(pair,2,0)}else{boundary::key(pair,0,2)};
    f.extra.push(extra);
    let items=f.active(pair,&a,&b,0.,active).collect::<Vec<_>>();
    w.push(items.len() as u32);
    for (i,j) in items{w.extend([i as u32,j as u32]);}
    d.slots=vec![Some(a),Some(b)];
    let part=f.cold(&d,pair,at,0.);
    w.push(part.is_some() as u32);
    let (i,j)=part.unwrap_or_default();
    w.extend([i as u32,j as u32]);
}
pub(crate) fn paths_for_k(indexed:bool,first:&[(u32,Aabb)],second:&[(u32,Aabb)])->Vec<(u32,Aabb)>{
    use step::Walk;
    let mut f=Fields::<TestIndex>::default();
    f.indexed=indexed;
    f.record(first);
    f.record(second);
    f.paths
}
