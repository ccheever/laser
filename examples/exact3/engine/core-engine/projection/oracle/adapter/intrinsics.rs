#[derive(Default)]
pub(super) struct Intrinsics(core::cell::RefCell<Vec<u64>>);
impl Intrinsics {
    fn exchange(&self, op:u32, node:u32, g:u32, bits:u64) -> Option<[u64;2]> {
        let mut map=self.0.borrow_mut();
        let mut result=[0;2];
        loop {
            match ce_bindings::ce_projection_intrinsic(&mut map,op,node,g,bits,&mut result).unwrap() {
                0 => return Some(result),
                1 => {
                    let n=map.len().checked_mul(2).unwrap().max(5);
                    map.resize(n,0);
                }
                5 => return None,
                status => panic!("invalid intrinsic loan {status}"),
            }
        }
    }
    pub(super) fn clear(&mut self) {self.exchange(4,0,0,0);}
    pub(super) fn is_empty(&self)->bool {self.exchange(3,0,0,0).is_none()}
    pub(super) fn insert(&mut self,node:u32,(g,(w,h)):(u32,(f32,f32))) {
        self.exchange(1,node,g,w.to_bits() as u64 | ((h.to_bits() as u64)<<32));
    }
    pub(super) fn remove(&mut self,node:&u32) {self.exchange(2,*node,0,0);}
    fn get(&self,node:&u32)->Option<(u32,(f32,f32))> {
        let [key,dim]=self.exchange(0,*node,0,0)?;
        Some(((key>>32) as u32,(f32::from_bits(dim as u32),f32::from_bits((dim>>32) as u32))))
    }
}
