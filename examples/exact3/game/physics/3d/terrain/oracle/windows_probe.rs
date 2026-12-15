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

pub(crate) fn discover_for_k(a:Proxy,b:Proxy,low:bool,path:Option<Aabb>,seen:u32,w:&mut Vec<u32>){
    use step::Walk;
    let pair=Pair{low:a.id,high:b.id};
    let other=if low{b.id}else{a.id};
    let mut d=Derived::default();
    let mut f=Fields::<TestIndex>::default();
    f.grids=vec![Some(TestIndex)];
    f.indexed=true;
    let key=|i|if low{boundary::key(pair,i,0)}else{boundary::key(pair,0,i)};
    let mut smaller=key(2);
    smaller.low.generation=0;
    let mut larger=key(1);
    larger.high.generation=2;
    f.extra.push(smaller);
    f.extra.push(key(2));
    f.extra.push(larger);
    d.slots=vec![Some(a),Some(b)];
    let sweeps=[(key(seen),[0,1],0.,V::ZERO,ccd::Support::Open)];
    if let Some(bound)=path{f.record(&[(other.index,bound)]);}
    for _ in 0..2{
        let grew=f.rediscovered(pair,&d,0.,&sweeps);
        w.push(grew.map_or(2,u32::from));
        let items=f.active(pair,d.body(pair.low).unwrap(),d.body(pair.high).unwrap(),0.,true).collect::<Vec<_>>();
        w.push(items.len() as u32);
        for (i,j) in items{w.extend([i as u32,j as u32]);}
    }
}
