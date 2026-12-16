impl FitContract {
    pub fn check(&self,path:&str,facts:&ModelFacts)->Result<(),Vec<Fault>> {
        let ext=facts.extents.unwrap_or_default();
        let off=facts.foot_pivot_offset.unwrap_or_default();
        let values=[facts.triangles,ext[0].to_bits(),ext[1].to_bits(),ext[2].to_bits(),
            off[0].to_bits(),off[1].to_bits(),off[2].to_bits()];
        let limits=[self.max_triangles,self.min_height_m.map(f32::to_bits),self.max_height_m.map(f32::to_bits),
            self.max_extent_m.map(f32::to_bits),self.max_foot_pivot_offset_m.map(f32::to_bits)];
        let mask=limits.iter().enumerate().fold(0,|m,(i,x)|m|(u32::from(x.is_some())<<i))
            |(u32::from(facts.extents.is_some())<<5)|(u32::from(facts.foot_pivot_offset.is_some())<<6);
        let mut extra=[0;2];
        let failed=ab_bridge::ab_fit(&values,&limits.map(Option::unwrap_or_default),mask,&mut extra).unwrap();
        if failed==0{return Ok(());}
        let mut faults=Vec::new();
        for index in 0..5 {
            if failed&(1<<index)==0 {continue;}
            let (mut dst,mut fix,mut sizes)=(vec![0;path.len()+384],vec![0;96],[0;2]);
            assert!(ab_bridge::ab_fit_fault(path.as_bytes(),index,&values,&limits.map(Option::unwrap_or_default),
                &extra,&mut dst,&mut fix,&mut sizes).unwrap());
            dst.truncate(sizes[0]as usize);
            fix.truncate(sizes[1]as usize);
            faults.push(Fault::new("A-fit",String::from_utf8(dst).unwrap(),std::str::from_utf8(&fix).unwrap()));
        }
        Err(faults)
    }
}

fn model_error(code:u32,bytes:&[u8],scale:f32)->Fault{
    let (mut dst,mut fix,mut ends)=([0;256],[0;96],[0;2]);
    assert!(ab_bridge::ab_fact_error(code,scale.to_bits(),bytes,&mut dst,&mut fix,&mut ends).unwrap());
    Fault::new(if code==4{"A-decode"}else{"A-fit"},String::from_utf8(dst[..ends[0]as usize].to_vec()).unwrap(),
        std::str::from_utf8(&fix[..ends[1]as usize]).unwrap())
}

pub fn baked_model_facts(baked:&BakedModel)->Result<ModelFacts,Fault>{
    let mut f=[0u32;21];
    let code=ab_bridge::ab_model_facts(&baked.record,baked.clips.len() as u32,&mut f).unwrap();
    if code!=0{return Err(model_error(code,&baked.record,0.));}
    let triple=|i:usize|(f[0]==0).then(||std::array::from_fn(|j|f32::from_bits(f[i+j])));
    Ok(ModelFacts{animated:f[0]!=0,bytes:f[1]as usize,vertices:f[2],triangles:f[3],parts:f[4],
        materials:f[5],nodes:f[6],pictures:f[7],clips:f[8]as usize,bounds_min:triple(9),
        bounds_max:triple(12),extents:triple(15),foot_pivot_offset:triple(18)})
}

pub fn normalize_static_record(record:&[u8],scale:f32)->Result<Vec<u8>,Fault>{
    let probe=ab_bridge::ab_normalize(record,scale.to_bits(),&mut []).unwrap();
    if probe!=255{return Err(model_error(probe,record,scale));}
    let mut bytes=vec![0;record.len()];
    let result=ab_bridge::ab_normalize(record,scale.to_bits(),&mut bytes).unwrap();
    if result!=0{return Err(model_error(result,record,scale));}
    Ok(bytes)
}

#[cfg(test)]
fn u32_le(bytes:&[u8],at:usize)->u32{
    u32::from_le_bytes(bytes[at..at+4].try_into().unwrap())
}
