    fn render_interleaved_realtime(&self,out:&mut [f32],sample_rate_hz:u32)->u32 {
        let frames=laser_k::ply_layout(out.len().try_into().unwrap(),0,false).unwrap();
        let outcome=self.render_chunks_realtime(frames as usize,sample_rate_hz,|offset,left,right|{
            laser_k::ply_stereo(left,right,&mut out[offset*2..(offset+left.len())*2]).unwrap();
        });
        let tail=finish(frames,outcome,false);
        laser_k::ply_silence_tail(out,tail.first).unwrap();
        tail.second
    }
    fn render_planar_realtime(&self,left:&mut [f32],right:&mut [f32],sample_rate_hz:u32)->u32 {
        let frames=laser_k::ply_layout(left.len().try_into().unwrap(),right.len().try_into().unwrap(),true).unwrap();
        let outcome=self.render_chunks_realtime(frames as usize,sample_rate_hz,|offset,l,r|{
            laser_k::ply_channel(left,l,offset.try_into().unwrap()).unwrap();
            laser_k::ply_channel(right,r,offset.try_into().unwrap()).unwrap();
        });
        let tail=finish(frames,outcome,true);
        laser_k::ply_silence_tail(left,tail.first).unwrap();
        laser_k::ply_silence_tail(right,tail.first).unwrap();
        tail.second
    }
}
fn finish(frames:u32,result:RenderOutcome,planar:bool)->laser_k::PlyPair{
    let (status,rate)=match result {
        RenderOutcome::Rendered=>(0,0),
        RenderOutcome::Silence=>(1,0),
        RenderOutcome::RateMismatch(rate)=>(2,rate),
    };
    laser_k::ply_tail(frames,status,rate,planar).unwrap()
}
