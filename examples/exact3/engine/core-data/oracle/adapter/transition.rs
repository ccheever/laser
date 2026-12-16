
impl Pages {
    fn transition(&self,delta:&Delta)->[u64;2] {
        let (tag,index)=match delta {
            Delta::Keep=>(0,0),
            Delta::Clear=>(1,0),
            Delta::Put{index,..}=>(2,*index as u64),
        };
        let mut r=[0;2];
        assert!(crate::k::cd_page_transition(tag,index,self.chunks.len() as u64,&mut r).unwrap());
        r
    }
}
