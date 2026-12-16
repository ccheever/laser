    fn render_interleaved_realtime(&self,out:&mut [f32],sample_rate_hz:u32)->u32 {
        let frames=laser_k::ply_layout(out.len() as u64,0,false).unwrap();
        let outcome=self.render_chunks_realtime(frames as usize,sample_rate_hz,|offset,left,right|{
            laser_k::ply_stereo(left,right,&mut out[offset*2..(offset+left.len())*2]).unwrap();
        });
        finish(out,frames,&outcome,false)
    }
    fn render_planar_realtime(&self,left:&mut [f32],right:&mut [f32],sample_rate_hz:u32)->u32 {
        let frames=laser_k::ply_layout(left.len() as u64,right.len() as u64,true).unwrap();
        let outcome=self.render_chunks_realtime(frames as usize,sample_rate_hz,|offset,l,r|{
            laser_k::ply_channel(&mut left[offset..offset+l.len()],l,0).unwrap();
            laser_k::ply_channel(&mut right[offset..offset+r.len()],r,0).unwrap();
        });
        finish(left,frames,&outcome,true);
        finish(right,frames,&outcome,true)
    }
}
// Each loan fits a K slice. The frame count and position span the entire host buffer.
fn finish(mut out:&mut [f32],frames:u64,result:&RenderOutcome,planar:bool)->u32{
    let (status,rate)=match *result {
        RenderOutcome::Rendered=>(0,0),
        RenderOutcome::Silence=>(1,0),
        RenderOutcome::RateMismatch(rate)=>(2,rate),
    };
    let mut at=0;
    loop {
        let (window,rest)=out.split_at_mut(out.len().min(u32::MAX as usize));
        let tail=laser_k::ply_tail(frames,at,status,rate,planar).unwrap();
        laser_k::ply_silence_tail(window,tail.first).unwrap();
        if rest.is_empty(){return tail.second;}
        at+=window.len() as u64;
        out=rest;
    }
}
