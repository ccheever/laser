#[derive(Default)]
pub(super) struct BitmapEdit(pub(super) [u64;11]);

impl RefusingChildren {
    pub(super) fn words(&self)->&[u64]{
        self.bits.as_ref().map_or(&[],|b|b.words.as_slice())
    }
    pub(super) fn count(&self)->usize{
        self.bits.as_ref().map_or(0,|b|b.count)
    }
    #[cfg(test)]
    pub(super) fn set_count_for_test(&mut self,n:usize){
        self.bits.as_mut().unwrap().count=n
    }
    fn next(&self,from:usize)->Option<usize>{
        let i=tree_k::la_tree_project_next(self.words(),tree_count(from)).unwrap();
        (i!=u32::MAX).then_some(i as usize)
    }
    pub(super) fn indices(&self)->impl Iterator<Item=usize>+'_{
        core::iter::successors(self.next(0),|&i|self.next(i+1))
    }
    #[cfg(test)]
    fn plan(&self,op:u32,i:usize,to:usize,value:bool)->BitmapEdit{
        let mut data=[0;11];
        tree_k::la_tree_project_bits(self.words(),tree_count(self.count()),op,tree_count(i),tree_count(to),value,&mut data).unwrap();
        BitmapEdit(data)
    }
    #[cfg(test)]
    fn inserting(&self,i:usize,value:bool)->BitmapEdit{self.plan(0,i,0,value)}
    #[cfg(test)]
    fn removing(&self,i:usize,n:usize)->BitmapEdit{self.plan(1,i,n,false)}
    #[cfg(test)]
    fn rotating(&self,i:usize,to:usize)->BitmapEdit{self.plan(2,i,to,false)}
    pub(super) fn set(&mut self,i:usize,value:bool){
        assert!(self.write_flag(i,value,&mut usize::MAX))
    }
    fn write_flag(&mut self,i:usize,value:bool,left:&mut usize)->bool{
        self.apply(&mut BitmapEdit::default(),left,true,i,value)
    }
    pub(super) fn advance(&mut self,edit:&mut BitmapEdit,left:&mut usize)->bool{
        self.apply(edit,left,false,0,false)
    }
    #[cfg(test)]
    fn complete(&mut self,mut edit:BitmapEdit){
        assert!(self.advance(&mut edit,&mut usize::MAX))
    }
    fn apply(&mut self,edit:&mut BitmapEdit,left:&mut usize,direct:bool,i:usize,value:bool)->bool{
        let mut stats=[self.words().len() as u64,self.count() as u64,(*left).min(u32::MAX as usize) as u64,0,0];
        let need=tree_k::la_tree_project_capacity(&edit.0,u32::try_from(stats[0]).unwrap(),direct,tree_count(i),value).unwrap();
        let mut b=self.bits.take().unwrap_or_default();
        b.words.resize(need as usize,0);
        let done=tree_k::la_tree_project_edit(&mut b.words,&mut edit.0,&mut stats,direct,tree_count(i),value).unwrap();
        b.words.truncate(stats[0] as usize);
        b.count=stats[1] as usize;
        *left-=stats[2] as usize;
        #[cfg(test)]
        { self.writes+=stats[3] as usize; b.shifted_words+=stats[4] as usize; }
        if stats[0]!=0 {self.bits=Some(b)}
        done
    }
}
