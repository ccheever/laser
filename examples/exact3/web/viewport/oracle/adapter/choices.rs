
// Own the buffers across calls. K publishes and selects the three samples.
struct DeriveStore {
    ends:Vec<u32>,
    ready:Vec<u8>,
    data:Vec<u8>,
}
impl DeriveStore {
    fn new(n:usize)->Self {
        Self{ends:vec![0;3*n+1],ready:vec![0;n],data:Vec::new()}
    }
    fn push(&mut self,id:usize,choices:Option<[Vec<u8>;3]>) {
        let [fine,coarse,none]=choices.unwrap_or_default();
        let size=self.data.len()+fine.len()+coarse.len()+none.len();
        self.data.resize(size,0);
        let used=k::web_viewport_choices(id.try_into().unwrap(),&fine,&coarse,&none,
            &mut self.ends,&mut self.ready,&mut self.data).unwrap();
        assert_eq!(usize::try_from(used).unwrap(),size);
    }
    fn get(&self,id:usize,sample:usize)->Option<&[u8]> {
        let mut span=[0;2];
        k::web_viewport_choice(id.try_into().ok()?,sample as u32,self.data.len().try_into().ok()?,
            &self.ends,&self.ready,&mut span).unwrap()
            .then(|| &self.data[span[0] as usize..span[1] as usize])
    }
}
