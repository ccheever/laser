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
        if count==u32::MAX {return Err("draw workspace exhausted")}
        let ops=descriptors.chunks_exact(6).take(count as usize).map(|r|match r[0] {
            0=>HwuiDrawOp::Group(f32::from_bits(r[2])),
            1=>HwuiDrawOp::Shape{
                geometry:record.nodes[r[1] as usize].shape.as_ref().unwrap().geometry.clone(),
                fill:(r[3]&1!=0).then_some(r[4]),stroke:(r[3]&2!=0).then_some(r[5]),width:f32::from_bits(r[2])},
            2=>HwuiDrawOp::VerticalGradient{top_rgba:r[4],bottom_rgba:r[5]},
            _=>unreachable!()
        }).collect();
        let raw=targets.as_bytes();
        let cap=ffi::and_target_slots(raw).map_err(|_|"target input exceeds K slice capacity")?;
        let mut rows=vec![ffi::AndroidTarget::default();cap as usize];
        let n=ffi::and_targets(raw,&mut rows).map_err(|_|"target input exceeds K slice capacity")? as usize;
        let hit_targets=rows.get(..n).ok_or("target workspace exhausted")?.iter().map(|r|{
            let start=r.start as usize;
            HwuiHitTarget{x:f32::from_bits(r.x),y:f32::from_bits(r.y),series_idx:r.series,point_idx:r.point,
                label:targets[start..start+r.length as usize].to_owned()}
        }).collect();
        Ok(Self{record,ops,hit_targets})
    }
    pub fn scrub_target(&self,pointer:f32)->Option<&HwuiHitTarget>{
        let rows=&self.hit_targets;
        let n=rows.len() as u64;
        if n==0 || !ffi::and_finite(pointer).unwrap() {return None}
        let mut bounds=[0,n];
        while bounds[0]!=bounds[1] {
            let probe=usize::try_from(ffi::and_mid(bounds[0],bounds[1]).unwrap()).unwrap();
            assert!(ffi::and_step(&mut bounds,rows[probe].x,pointer).unwrap());
        }
        let lo=bounds[0];
        let x=|i:u64| usize::try_from(i).ok().and_then(|p| rows.get(p)).map_or(0.,|t| t.x);
        let index=ffi::and_nearer(lo,n,x(lo.wrapping_sub(1)),x(lo),pointer).unwrap();
        rows.get(usize::try_from(index).ok()?)
    }
}
