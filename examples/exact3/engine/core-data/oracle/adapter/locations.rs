
// The derive index lives in the K session. Vec holds the payloads
// required for the public committed() -> Option<&Value> borrow.
#[derive(Default)]
struct Locations {
    positions: KeyCharges,
    payloads: Vec<View>,
}

impl Locations {
    fn insert(&mut self,derive:usize,view:View) {
        self.positions.record(derive.try_into().unwrap(),self.payloads.len());
        self.payloads.push(view);
    }
    fn get(&self,derive:&usize)->Option<&View> {
        self.payloads.get(self.positions.get((*derive).try_into().ok()?)?)
    }
    fn values(&self)->core::slice::Iter<'_,View> {self.payloads.iter()}
    fn values_mut(&mut self)->core::slice::IterMut<'_,View> {self.payloads.iter_mut()}
}
impl core::ops::Index<&usize> for Locations {
    type Output=View;
    fn index(&self,key:&usize)->&View {self.get(key).unwrap()}
}
