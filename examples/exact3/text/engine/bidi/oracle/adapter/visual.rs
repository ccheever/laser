pub(crate) struct VisualOrder {
    job: te_direction::host::Session,
    origin: usize,
    count: usize,
    #[cfg(test)]
    level_reads: usize,
    #[cfg(test)]
    whole_seek: bool,
    pub(crate) result: VisualLine,
}

impl VisualOrder {
    pub(crate) fn new(range:Range<usize>, base:u8, hyphen:Option<(usize,u8)>) -> Self {
        // The owner addresses a loan from zero. Preserve absolute host
        // coordinates even when the first cell does not fit in a K index.
        let origin=range.start;
        let count=range.len();
        let (index,level)=hyphen.map_or((u32::MAX,0),|(i,l)|(u32::try_from(i.wrapping_sub(origin)).unwrap_or(u32::MAX),l as u32));
        let mut job=te_direction::host::Session::new(1).unwrap();
        job.create(0).unwrap();
        assert!(job.line_begin(0,0,count.try_into().unwrap(),base.into(),index,level).unwrap());
        Self {
            job,origin,count,
            #[cfg(test)]
            level_reads:0,
            #[cfg(test)]
            whole_seek:false,
            result:VisualLine{levels:vec![],order:vec![]},
        }
    }
    pub(crate) fn with_paint_positions(mut self,beside:bool)->Self{
        assert!(self.job.policy(0,0,beside.into()).unwrap());
        self
    }
    pub(crate) fn with_trailing_places(mut self,from:usize)->Self{
        assert!(self.job.policy(0,1,from.saturating_sub(self.origin).try_into().unwrap_or(u32::MAX)).unwrap());
        self
    }
    pub(crate) fn with_kept_spaces(mut self,keep:bool)->Self{
        assert!(self.job.policy(0,2,keep.into()).unwrap());
        self
    }
    pub(crate) fn step(&mut self,p:&Paragraph)->bool{
        loop {
            let offset=self.job.index(0,p.levels.is_empty()).unwrap();
            let idx=self.origin.saturating_add(offset as usize);
            let level=match p.levels.get(idx) {
                None=>u32::MAX, Some(None)=>255, Some(Some(255))=>256, Some(Some(l))=>u32::from(*l)
            };
            let cls=p.original.get(idx).map_or(u32::MAX,|&c|c as u32);
            let status=self.job.step(0,cls,level).unwrap();
            #[cfg(test)] {self.level_reads=self.job.reads(0).unwrap() as usize;}
            match status {
                0=>{
                    let mut levels=vec![0;self.count];
                    let mut order=vec![0;self.job.ordered(0).unwrap() as usize];
                    assert!(self.job.copy_line(0,&mut levels,&mut order).unwrap());
                    self.result.levels=levels.into_iter().map(|l|match l {255=>None,256=>Some(255),v=>Some(v.try_into().unwrap())}).collect();
                    self.result.order=order.into_iter().map(|i|self.origin+i as usize).collect();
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
