#[derive(Default)]
pub(super) struct Messages{
    order: Vec<u64>,
    pool: Vec<Option<SurfaceMessage>>,
    free: Vec<u64>,
}
impl Messages{
    pub(super) fn len(&self)->usize { self.order.len() }
    pub(super) fn extend(&mut self, batch: Vec<SurfaceMessage>){
        for msg in batch{
            let id=if let Some(id)=self.free.pop(){
                self.pool[(id-1) as usize]=Some(msg);
                id
            } else {
                self.pool.push(Some(msg));
                self.pool.len() as u64
            };
            self.order.push(id);
        }
    }
}
