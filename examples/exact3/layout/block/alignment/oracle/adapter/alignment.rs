fn align(input:Row)->Reply{
    let bytes=input.into_iter().flat_map(u32::to_le_bytes).collect::<Vec<_>>();
    let mut d=[0;16];
    assert!(lb_native::lb_alignment_call(&bytes,&mut d).unwrap());d
}
fn unit(v:u32)->U{U::from_raw(v as i32)}
impl Alignment{
    pub(super) fn new(style:&BoxStyle)->Self{
        let d=align(row(&[0,style.align_content as u32]));
        Self{divisor:(d[1]!=0).then_some(d[0] as i32),..Default::default()}
    }
    pub(super) fn is_active(&self)->bool{
        align(row(&[5,self.divisor.unwrap_or(0) as u32]))[0]!=0
    }
    pub(super) fn begin(&mut self,free:U)->bool{
        let d=align(row(&[1,self.divisor.unwrap_or(0) as u32,word(free)]));
        self.shift=unit(d[0]);d[1]!=0
    }
    pub(super) fn step(&mut self,f:&mut MeasuredBlockFrame)->bool{
        let mut r=step_row(self,f);
        let mut d=align(r);
        if d[0]==3{
            let moved=f.lines.as_mut().unwrap().shift_one(&mut self.line,&mut self.coordinate,self.shift);
            r[9]=if moved{2}else{1};
            d=align(r);
        }
        match d[0]{
            1=>f.children[self.child].y=unit(d[3]),
            2=>{
                let p=&mut f.extras.as_deref_mut().unwrap().pending_oof[self.positioned];
                p.static_position.y=unit(d[3]);
                if d[4]!=0{p.containing_block.as_mut().unwrap().padding_box.y=unit(d[5]);}
            }
            4=>(),
            0=>{
                f.baselines.first=f.baselines.first.map(|_|unit(d[6]));
                f.baselines.last=f.baselines.last.map(|_|unit(d[7]));
                f.overflow.y=unit(d[8]);f.overflow.height=unit(d[9]);
                if d[10]!=0{f.scroll_content_mut().unwrap().shift_block(self.shift);}
            }
            _=>unreachable!()
        }
        self.child=d[1] as usize;self.positioned=d[2] as usize;
        #[cfg(debug_assertions)]
        {f.aligned_records+=d[11];}
        d[0]==0
    }
}
