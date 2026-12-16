
// Expose the vendored wire adapter's packed representation in this
// integration workspace only. No typed clone of the old graph survives.
impl WidgetCellGraph {
    pub fn sh_loan(&self)->(&[u64],&[u8]){
        (&self.s.w,&self.s.b)
    }
    pub fn sh_restore(&mut self, words:Vec<u64>, data:Vec<u8>){
        let mut read=Read::new(&data,&words[1..]);
        for value in self.s.values.iter_mut().chain(&mut self.s.calc){*value=read.val();}
        for series in &mut self.s.points {
            *series=read.list(|r|SeriesPoint{x:r.x(),y:r.x()});
        }
        self.last_turn_ops=words[0] as usize;
        self.s.info=k::SwTurn{words:words.len() as _,bytes:data.len() as _,changed:false,err:0};
        self.s.w=words;
        self.s.b=data;
    }
}
