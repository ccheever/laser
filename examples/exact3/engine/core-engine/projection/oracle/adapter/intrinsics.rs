// The generated session owns the K arena. The engine's get(&self)
// signature requires an exclusive, short-lived borrow of the binding.
pub(super) struct Intrinsics(core::cell::RefCell<ce_bindings::host::Session>);

impl Default for Intrinsics {
    fn default() -> Self {
        let mut owner=ce_bindings::host::Session::new(1).unwrap();
        owner.create(0).unwrap();
        Self(core::cell::RefCell::new(owner))
    }
}
impl Intrinsics {
    fn exchange(&self, op:u32, node:u32, generation:u32, bits:u64) -> Option<[u64;2]> {
        let mut result=[0;2];
        match self.0.borrow_mut().exchange(0,op,node,generation,bits,&mut result).unwrap(){
            0=>Some(result),
            5=>None,
            code=>panic!("intrinsic owner returned {code}"),
        }
    }
    pub(super) fn clear(&mut self) {self.exchange(4,0,0,0);}
    pub(super) fn is_empty(&self)->bool {self.0.borrow_mut().length(0).unwrap()==0}
    pub(super) fn insert(&mut self,node:u32,(g,(w,h)):(u32,(f32,f32))) {
        self.exchange(1,node,g,w.to_bits() as u64 | ((h.to_bits() as u64)<<32));
    }
    pub(super) fn remove(&mut self,node:&u32) {self.exchange(2,*node,0,0);}
    fn get(&self,node:&u32)->Option<(u32,(f32,f32))> {
        let [key,dim]=self.exchange(0,*node,0,0)?;
        Some(((key>>32) as u32,(f32::from_bits(dim as u32),f32::from_bits((dim>>32) as u32))))
    }
}
