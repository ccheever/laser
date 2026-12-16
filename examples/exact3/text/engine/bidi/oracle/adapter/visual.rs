pub(crate) struct VisualOrder {
    job: te_direction::host::Session,
    count: usize,
    paint: bool,
    beside: bool,
    places: u32,
    keep: bool,
    #[cfg(test)]
    level_reads: usize,
    #[cfg(test)]
    whole_seek: bool,
    pub(crate) result: VisualLine,
}

impl VisualOrder {
    pub(crate) fn new(range:Range<usize>, base:u8, hyphen:Option<(usize,u8)>) -> Self {
        let count=range.len();
        let (index,level)=hyphen.map_or((u32::MAX,0),|(i,l)|(i.try_into().unwrap(),l as u32));
        let mut job=te_direction::host::Session::new(1).unwrap();
        job.create(0).unwrap();
        assert!(job.line_begin(0,range.start.try_into().unwrap(),count.try_into().unwrap(),base.into(),index,level).unwrap());
        Self {
            job,count,paint:false,beside:true,places:u32::MAX,keep:false,
            #[cfg(test)]
            level_reads:0,
            #[cfg(test)]
            whole_seek:false,
            result:VisualLine{levels:vec![],order:vec![]},
        }
    }
    fn apply(mut self)->Self{
        assert!(self.job.policy(0,self.paint,self.beside,self.places,self.keep).unwrap());
        self
    }
    pub(crate) fn with_paint_positions(mut self,beside:bool)->Self{
        self.paint=true;
        self.beside=beside;
        self.apply()
    }
    pub(crate) fn with_trailing_places(mut self,from:usize)->Self{
        self.places=from.try_into().unwrap_or(u32::MAX);
        self.apply()
    }
    pub(crate) fn with_kept_spaces(mut self,keep:bool)->Self{
        self.keep=keep;
        self.apply()
    }
    pub(crate) fn step(&mut self,p:&Paragraph)->bool{
        loop {
            let idx=self.job.index(0,p.levels.is_empty()).unwrap() as usize;
            let level=p.levels.get(idx).copied().flatten().unwrap_or(255);
            let cls=p.original.get(idx).map_or(u32::MAX,|&c|c as u32);
            let status=self.job.step(0,cls,level as u32).unwrap();
            #[cfg(test)] {self.level_reads=self.job.reads(0).unwrap() as usize;}
            match status {
                0=>{
                    let mut levels=vec![0;self.count];
                    let mut order=vec![0;self.job.ordered(0).unwrap() as usize];
                    assert!(self.job.copy_line(0,&mut levels,&mut order).unwrap());
                    self.result.levels=levels.into_iter().map(|l|(l!=255).then_some(l as u8)).collect();
                    self.result.order=order.into_iter().map(|i|i as usize).collect();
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
