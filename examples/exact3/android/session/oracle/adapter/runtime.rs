impl HwuiVectorScene {
    pub fn decode(wire:&[u8], top:u32, bottom:u32, targets:&str, dark:bool) -> Result<Self,&'static str> {
        let wire=&wire[..wire.len().min(65537)];
        let mut tape = vec![0; wire.len().min(65536)*2+8192];
        let status=ffi::vector_decode_runtime(wire,&mut tape).unwrap();
        if status as u32 != 0 { return Err(ERRORS[status as u32 as usize]) }
        tape.truncate((status>>32) as usize);
        let record=Tape(tape.iter()).record();
        let mut descriptors=vec![0;6*(record.nodes.len()+1)];
        let count=ffi::and_draw(&tape,top,bottom,dark,&mut descriptors).unwrap();
        let ops=descriptors.chunks_exact(6).take(count as usize).map(|r|match r[0] {
            0=>HwuiDrawOp::Group(f32::from_bits(r[2])),
            1=>HwuiDrawOp::Shape{
                geometry:record.nodes[r[1] as usize].shape.as_ref().unwrap().geometry.clone(),
                fill:(r[3]&1!=0).then_some(r[4]),stroke:(r[3]&2!=0).then_some(r[5]),width:f32::from_bits(r[2])},
            2=>HwuiDrawOp::VerticalGradient{top_rgba:r[4],bottom_rgba:r[5]},
            _=>unreachable!()
        }).collect();
        let mut rows=vec![0;6*(targets.len()/8+1)];
        let mut tmp=vec![0;rows.len()];
        let n=ffi::and_targets(targets.as_bytes(),&mut rows,&mut tmp).unwrap() as usize;
        let hit_targets=rows[..6*n].chunks_exact(6).map(|r|{
            let start=r[4] as usize;
            HwuiHitTarget{x:f32::from_bits(r[0]),y:f32::from_bits(r[1]),series_idx:r[2],point_idx:r[3],
                label:targets[start..start+r[5] as usize].to_owned()}
        }).collect();
        Ok(Self{record,ops,hit_targets})
    }
    pub fn scrub_target(&self,pointer:f32)->Option<&HwuiHitTarget>{
        let rows=&self.hit_targets;
        let n=u32::try_from(rows.len()).unwrap();
        if n==0 || !ffi::and_finite(pointer).unwrap() {return None}
        let (mut lo,mut hi)=(0,n);
        while lo!=hi {
            let probe=ffi::and_mid(lo,hi).unwrap();
            let bounds=ffi::and_step(lo,hi,rows[probe as usize].x,pointer).unwrap();
            (lo,hi)=(bounds as u32,(bounds>>32) as u32);
        }
        let x=|i:u32| rows.get(i as usize).map_or(0.,|t| t.x);
        let index=ffi::and_nearer(lo,n,x(lo.wrapping_sub(1)),x(lo),pointer).unwrap();
        rows.get(index as usize)
    }
}
