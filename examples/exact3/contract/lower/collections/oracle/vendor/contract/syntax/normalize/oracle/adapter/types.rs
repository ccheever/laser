use std::collections::BTreeMap;
const NIL: u64 = u32::MAX as u64;
macro_rules! scalar {
 ($($t:ty),*) => { $(impl Wire for $t{
    fn write(&self,_:&mut Input)->u64{*self as u64}
    fn read(_:&Output,id:u64)->Self{id.try_into().unwrap()}
 })* };
}
scalar!(u8, u16, usize);
impl Wire for i32 {
    fn write(&self, _: &mut Input) -> u64 {
        *self as u32 as u64
    }
    fn read(_: &Output, id: u64) -> Self {
        u32::try_from(id).unwrap() as i32
    }
}
impl Wire for [u16; 2] {
    fn write(&self, w: &mut Input) -> u64 {
        w.row(178, 0, &self.map(u64::from))
    }
    fn read(d: &Output, id: u64) -> Self {
        let a = d.row(id, 178).1;
        [a[0].try_into().unwrap(), a[1].try_into().unwrap()]
    }
}
macro_rules! string {
 ($($t:ty),*) => { $(impl Wire for $t{
    fn write(&self,w:&mut Input)->u64{self.to_string().write(w)}
    fn read(d:&Output,id:u64)->Self{String::read(d,id).into()}
 })* };
}
string!(Box<str>, std::sync::Arc<str>);
impl Wire for &'static str {
    fn write(&self, w: &mut Input) -> u64 {
        self.to_string().write(w)
    }
    fn read(d: &Output, id: u64) -> Self {
        static_id(&String::read(d, id))
    }
}
// Non-vNext name tables never enter the pass. The adapter reattaches the
// caller's exact tables, including the private expression extents.
impl Wire for NameSpans {
    fn write(&self, w: &mut Input) -> u64 {
        let [e0, e1, e2, e3, empty] = [(); 5].map(|_| w.range(1, 0));
        let exprs = w.row(17, 0, &[empty]);
        let vn = self.vnext().map_or(NIL, |x| x.write(w));
        w.row(16, 0, &[e0, e1, e2, e3, exprs, NIL, vn])
    }
    fn read(d: &Output, id: u64) -> Self {
        let mut names = NameSpans::default();
        let vn = d.row(id, 16).1[6];
        if vn != NIL {
            *names.vnext_mut() = Wire::read(d, vn);
        }
        names
    }
}
