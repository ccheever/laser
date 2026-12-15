    fn lb_scroll(input:[u32;32])->[u32;16]{
        let bytes=input.into_iter().flat_map(u32::to_le_bytes).collect::<alloc::vec::Vec<_>>();
        let mut result=[0;16];
        assert!(lb_native::lb_alignment_call(&bytes,&mut result).unwrap());result
    }
    pub fn shift_block(&mut self,shift:U){
        let mut r=lb_scroll_row(self,4);r[9]=shift.raw() as u32;
        let d=Self::lb_scroll(r);
        for (i,b) in self.bounds.iter_mut().enumerate(){
            *b=(d[2*i] as u64|((d[2*i+1] as u64)<<32)) as i64;
        }
    }
    pub fn finish(self,s:&BoxStyle,size:LayoutSize,reverse:[bool;2])->Option<alloc::boxed::Box<ScrollGeometry>>{
        let d=Self::lb_scroll(lb_finish_row(&self,s,size,reverse));
        if d[0]==0{return None}
        let u=|i:usize|U::from_raw(d[i] as i32);
        let rect=|i|LayoutRect{x:u(i),y:u(i+1),width:u(i+2),height:u(i+3)};
        Some(alloc::boxed::Box::new(ScrollGeometry{port:rect(1),overflow:rect(5)}))
    }
