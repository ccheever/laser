// Attached only to a scheduled Preparation. Layout still owns typed drops.
// Keep the exact size hint so its existing small-iterator policy is preserved.
struct TeInput(Items);
struct TePages {
    full: alloc::vec::IntoIter<Vec<crate::items::Item>>,
    tail: Option<Vec<crate::items::Item>>,
    schedule_store: prep_schedule::host::Session,
    delivered: Option<(u32,u32)>,
}
impl Iterator for TePages {
    type Item=Vec<crate::items::Item>;
    fn size_hint(&self)->(usize,Option<usize>){
        let n=self.full.len()+usize::from(self.tail.is_some());
        (n,Some(n))
    }
    fn next(&mut self)->Option<Self::Item>{
        if let Some((id,count))=self.delivered.take(){
            assert!(self.schedule_store.commit(0,id,count).unwrap());
        }
        let tail=self.tail.as_ref()?;
        let request=self.schedule_store.front(0,self.full.len().try_into().unwrap(),tail.len().try_into().unwrap()).unwrap();
        assert_ne!(request,u64::MAX);
        let page=if request>>32==1 {self.tail.take().unwrap()} else {self.full.next().unwrap()};
        self.delivered=Some((request as u32,page.len() as u32));
        Some(page)
    }
}
impl Drop for TeInput {
    fn drop(&mut self) {
        let (arena,full,tail)=self.0.take_prepare_pages();
        let mut schedule_store=prep_schedule::host::Session::new(1).unwrap();
        schedule_store.create(0).unwrap();
        arena.retire_values(TePages {
            full:full.into_iter(),tail:Some(tail),schedule_store,delivered:None
        });
    }
}
