#[derive(Default)]
struct Trace {
    rows:Vec<(String,Option<Place>,[u32;2])>
}
trait Look {
    fn record(self,t:&mut Trace);
}
impl Look for Place {
    fn record(self,t:&mut Trace){t.rows.last_mut().unwrap().1=Some(self);}
}
impl Look for Solid {
    fn record(self,t:&mut Trace){t.rows.last_mut().unwrap().2=[self.shape.0,self.material.0];}
}
impl Look for Lamp {
    fn record(self,t:&mut Trace){t.rows.last_mut().unwrap().2=[255,0];}
}
impl Trace{
    fn instance(&mut self,name:&str)->&mut Self{
        self.rows.push((name.into(),None,[0;2]));
        self
    }
    fn look(&mut self,look:impl Look)->&mut Self{
        look.record(self);
        self
    }
}
fn trace(v:&mut String){
    let mut trace=Trace::default();
    record(&mut trace,Mood::GoldenHour);
    let mut h=1u64;
    let mut feed=|x:u32|h=h.wrapping_mul(65599).wrapping_add(x.into());
    for (name,place,ids) in &trace.rows{
        for b in name.bytes(){feed(b.into())}
        feed(ids[0]);feed(ids[1]);
        let pose=place.as_ref().unwrap().0;
        let (p,r,s)=(pose.translation,pose.rotation,pose.scale);
        for x in [p.x,p.y,p.z,s.x,s.y,s.z,r.y,r.w]{feed(x.to_bits())}
    }
    writeln!(v,"pub fn test_instances() -> bool:\n\treturn ct_trace({})=={h}",trace.rows.len()).unwrap();
}
