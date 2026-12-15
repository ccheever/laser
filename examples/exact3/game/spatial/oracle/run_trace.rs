// Compiled beside the unchanged private Members implementation in scratch.
struct Observed(Members);
impl std::ops::Deref for Observed {
    type Target=Members;
    fn deref(&self)->&Members{&self.0}
}
impl std::ops::DerefMut for Observed {
    fn deref_mut(&mut self)->&mut Members{&mut self.0}
}
thread_local!{
    static LOG:std::cell::RefCell<std::io::BufWriter<std::fs::File>>=std::cell::RefCell::new(
        std::io::BufWriter::new(std::fs::File::create(std::thread::current().name().unwrap().split("::").last().unwrap()).unwrap()));
}
fn trace(kind:u32,mask:u32,at:u32,v:Item,c:Cost,layers:u32){
    use std::io::Write;
    let mut fields=vec![kind,mask,at,v.index,v.sides.into()];
    fields.extend(v.bits());
    fields.extend([c.compared as u32,c.moved as u32,c.growth as u32,c.masks as u32,layers,c.allocations as u32]);
    LOG.with(|f|{let mut stream=f.borrow_mut();for field in fields{stream.write_all(&field.to_le_bytes()).unwrap();}});
}
impl Observed {
    fn new(shifting:bool)->Self{Self(Members::new(shifting))}
    fn add(&mut self,item:Item,mask:u32)->(u32,Cost){
        let (at,c)=self.0.add(item,mask);
        trace(0,mask,at,item,c,self.layers());
        (at,c)
    }
    fn take(&mut self,at:u32,mask:u32,mut f:impl FnMut(&Item,u32))->Cost{
        let mut removed=self.0.runs.iter().find(|r|r.mask==mask).unwrap().items[at as usize];
        let c=self.0.take(at,mask,|v,pos|{removed=*v;f(v,pos)});
        trace(1,mask,at,removed,c,self.layers());
        c
    }
    fn reshape(&mut self,at:u32,mask:u32,min:[f32;3],max:[f32;3])->Cost{
        let c=self.0.reshape(at,mask,min,max);
        let item=self.0.runs.iter().find(|r|r.mask==mask).unwrap().items[at as usize];
        trace(2,mask,at,item,c,self.layers());
        c
    }
}

// Interleave masks and empty whole runs. Reuse the resulting spare buffers
// for different masks and cross the outer directory's growth boundaries.
#[test]
fn masks_grow_and_recycle(){
    let mut s=Observed::new(false);
    let mut seed=0x241b_70d3_u32;
    for round in 0..4 {
        for i in 0..19 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let mask=1+((i*7+round)%19)+round*19;
            let item=Item{min:[0.;3],max:[1.;3],index:seed,sides:0};
            s.add(item,mask);
        }
        for j in 1..=19 {s.take(0,j+round*19,|_,_|unreachable!());}
        assert_eq!(s.layers(),0);
        assert_eq!(s.len(),0);
    }
}
