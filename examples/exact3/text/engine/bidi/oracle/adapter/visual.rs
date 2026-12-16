pub(crate) struct VisualOrder {
    state: [u32;21],
    scratch: Vec<u32>,
    #[cfg(test)]
    level_reads: usize,
    #[cfg(test)]
    whole_seek: bool,
    pub(crate) result: VisualLine,
}
impl VisualOrder {
    pub(crate) fn new(range:Range<usize>, base:u8, hyphen:Option<(usize,u8)>) -> Self {
        let n=u32::try_from(range.len()).unwrap();
        let (index,l)=hyphen.map_or((u32::MAX,0),|(i,l)|(i.try_into().unwrap(),l as u32));
        let mut state = [0;21];
        assert!(engine_k::te_visual_begin(&mut state,range.start.try_into().unwrap(),n,base as u32,index,l).unwrap());
        Self {
            state,
            scratch:vec![0;2*range.len()],
            #[cfg(test)]
            level_reads:0,
            #[cfg(test)]
            whole_seek:false,
            result: VisualLine{levels:vec![],order:vec![]},
        }
    }
    pub(crate) fn with_paint_positions(mut self,beside:bool)->Self {
        self.state[7]=1; self.state[8]=beside as u32; self
    }
    pub(crate) fn with_trailing_places(mut self,from:usize)->Self {
        self.state[9]=from.try_into().unwrap_or(u32::MAX);self
    }
    pub(crate) fn with_kept_spaces(mut self,keep:bool)->Self {
        self.state[10]=keep as u32;self
    }
    pub(crate) fn step(&mut self,p:&Paragraph)->bool {
        let q=&mut self.state;
        q[20]=p.levels.is_empty() as u32;
        loop {
            let idx=engine_k::te_visual_index(q).unwrap() as usize;
            let level=p.levels.get(idx).copied().flatten().unwrap_or(255);
            let cls=p.original.get(idx).map_or(u32::MAX,|&c|c as u32);
            let status=engine_k::te_visual_step(q,&mut self.scratch,cls,level as u32).unwrap();
            #[cfg(test)] {self.level_reads=q[17] as usize;}
            match status {
                0=>{
                    let n=q[2] as usize;
                    self.result.levels=self.scratch[..n].iter().map(|&l|(l!=255).then_some(l as u8)).collect();
                    self.result.order=self.scratch[n..n+q[16] as usize].iter().map(|&i|i as usize).collect();
                    return true
                }
                1=>return false,
                2=>continue,
                3=>{
                    #[cfg(test)]
                    if self.whole_seek {continue}
                    return false
                }
                _=>panic!("bad visual order loan")
            }
        }
    }
}
