#[derive(Default)]
pub(super) struct Messages{
    order: Vec<u64>,
    pool: Vec<Option<SurfaceMessage>>,
}
impl Messages{
    pub(super) fn len(&self)->usize { self.order.len() }
    pub(super) fn extend(&mut self, batch: Vec<SurfaceMessage>){
        for msg in batch{
            self.pool.push(Some(msg));
            self.order.push(self.pool.len() as u64);
        }
    }
}
