// Compare the production stores with the same live row / event recorder.
// Capture the two downstream callback streams separately.
impl Box3 {
    fn raw(self) -> k::RcBox3 { raw(self) }
}
struct Table {
    bounds: Vec<Box3>, ids: Vec<u32>, queued: Vec<u32>
}
struct Spatial {
    mesh: Vec<k::RcSpatialMesh>, ids: Vec<u32>, queued: Vec<u32>, arrival: u32
}
include!("catalog.rs");
struct Sink<T> {
    rows: Vec<Option<()>>, table: T, touched: Vec<u32>
}
impl<T> Sink<T> {
    fn spatial(&self)->Option<&T> { Some(&self.table) }
    fn spatial_mut(&mut self)->Option<&mut T> { Some(&mut self.table) }
    fn invalidate_bound(&mut self,i:u32) { self.touched.push(i); }
}
impl Table { fn queue(&mut self,i:u32) { self.queued.push(i); } }
impl Spatial { fn queue(&mut self,i:u32) { self.queued.push(i); } }
fn stores(b: Box3,n:usize,ids:Vec<u32>,live:Vec<Option<()>>,epoch:u32) -> (Sink<Table>,Sink<Spatial>) {
    let table=Table{bounds:vec![b;n],ids:ids.clone(),queued:vec![]};
    let row=k::RcSpatialMesh{local:raw(b),stamp:1};
    let mesh=Spatial{mesh:vec![row;n],ids,queued:vec![],arrival:epoch};
    (Sink{rows:live.clone(),table,touched:vec![]},
     Sink{rows:live,table:mesh,touched:vec![]})
}
fn check_arrival(a:&Sink<Table>,r:&Sink<Spatial>) {
    assert_eq!(a.touched,r.touched);
    assert_eq!(a.table.queued,r.table.queued);
    assert_eq!(a.table.bounds.len(),r.table.mesh.len());
    for (b,row) in a.table.bounds.iter().zip(&r.table.mesh) {
        assert_eq!(bits(*b),words(row.local));
    }
}
fn arrival(i:u32,seed:u32,b:Box3,c:Box3) {
    let mut ids=vec![0,1,u32::MAX,2,3,seed%4,(seed>>4)%4];
    if i%97==0 {
        ids.extend((ids.len()..129).map(|j| (j as u32 ^ seed)%6));
    }
    let live=(0..ids.len()).map(|j| ((seed>>(j%32))&1!=0).then_some(())).collect();
    ids.push(0); // Spare storage past the live and retired rows.
    let (mut a,mut r)=stores(b,4,ids,live,if i%7==0 {u32::MAX} else {1});
    let index=seed%4;
    a.replace_bound(index,c);
    r.replace_bound(index,c);
    check_arrival(&a,&r);
    let one=(BoundId(1,0,index),b.lo,b.hi);
    let other=(BoundId(1,0,(seed>>8)%4),c.lo,c.hi);
    let mut batch=[one;65];
    let len=if i%97==0 {65} else {2+(i as usize%3)};
    batch[len-1]=other;
    for input in [&batch[..len],&batch[..1]] {
        a.arriving_bounds(input);
        r.arriving_bounds(input);
        check_arrival(&a,&r);
    }
}
