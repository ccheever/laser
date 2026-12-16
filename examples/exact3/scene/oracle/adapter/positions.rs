pub(crate) struct PresentedIndex {
    route: u32,
    visits: Vec<u64>,
    slots: Vec<u32>,
}

#[cfg(test)]
impl PresentedStack<'_> {
    pub(crate) fn index(&self) -> crate::Refused<PresentedIndex> { self.index_counted(||{}) }

    fn index_counted(&self, mut step:impl FnMut())->crate::Refused<PresentedIndex>{
        let mut slots=vec![0;self.visits.len()];
        let count=scene_k::ffi::scene_positions(self.visits,&mut slots).unwrap();
        if count==u64::MAX {return Err("a navigation stack order exceeds 31 bits; split the stack".into())}
        for _ in 0..count { step() }
        Ok(PresentedIndex{route:self.route,visits:self.visits.to_vec(),slots})
    }
}
impl crate::Entry {
    pub fn stack(&self)->Option<u32> {
        core::num::NonZeroU32::new(scene_k::ffi::scene_stack(self.presented_stack).unwrap()).map(|x|x.get())
    }
    #[cfg(test)]
    pub(crate) fn with_indexed_selection(self, selection:Option<&PresentedIndex>)->Self{
        self.select_indexed_counted(selection,||{})
    }
    #[cfg(test)]
    fn select_indexed_counted(self, selection:Option<&PresentedIndex>, compared:impl FnMut())->Self{
        self.select_k(selection.map(|s|(s.route,&s.visits[..],&s.slots[..])),false,compared).expect("an indexed order was checked at insertion")
    }
    #[cfg(test)]
    fn select_linear(self, selection:Option<PresentedStack<'_>>, compared:impl FnMut())->crate::Refused<Self>{
        self.select_k(selection.map(|s|(s.route,s.visits,&[][..])),true,compared)
    }
    #[cfg(test)]
    fn select_k(mut self,selection:Option<(u32,&[u64],&[u32])>,linear:bool,mut compared:impl FnMut())->crate::Refused<Self> {
        let (route,visits,slots)=selection.unwrap_or((0,&[],&[]));
        let mut count=[0];
        let entry=self.order as u64 | (self.presented_stack as u64)<<32;
        let result=scene_k::ffi::scene_present(visits,slots,route,selection.is_some(),linear,self.visit,entry,&mut count).unwrap();
        for _ in 0..count[0] { compared() }
        if linear && count[0]!=0 && result as u32==u32::MAX-1 {
            return Err("a navigation stack order exceeds 31 bits; split the stack".into())
        }
        self.order=result as u32;
        self.presented_stack=(result>>32) as u32;
        Ok(self)
    }
}
