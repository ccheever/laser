// The physics-core projection can import the packed hull directly.
// Only the caller's final delivery buffer crosses the ABI.
impl Geometry {
    fn next_packet(&self,at:Pose,area:kg::P3Box,start:u32,cast:bool)->Result<Option<(u32,Convex)>,StepError>{
        let frame=k_frame(self);
        let pose=k_pose(at);
        let mut raw=Vec::new();
        loop {
            let packet=kg::p3_geo_packet(&frame,k_store(self),&pose,&area,start,cast,&mut raw).unwrap();
            match packet.status {
                0 if packet.used==0=>return Ok(None),
                0=>{
                    raw.truncate(packet.used as usize);
                    return Ok(Some((packet.next,Convex::from_geometry_words(raw))));
                }
                1=>return Err(StepError::Invalid("query shape bounds")),
                8=>{
                    assert!(packet.needed as usize>raw.len());
                    raw.resize(packet.needed as usize,0);
                }
                other=>panic!("query delivery {other}"),
            }
        }
    }
    fn query_checked(&self,at:Pose,cast:bool)->Result<Convex,StepError>{
        let part=self.next_packet(at,kg::P3Box::default(),0,cast)?;
        Ok(part.expect("one closed convex shape").1)
    }
}
pub(crate) fn query_parts(p:&Proxy,bounds:Aabb,mut visit:impl FnMut(Convex)){
    let area=kg::P3Box{lo:kv(bounds.min),hi:kv(bounds.max)};
    let mut start=0;
    while let Some((next,part))=p.parts.next_packet(p.body.pose,area,start,false).unwrap(){
        visit(part);
        start=next;
    }
}
