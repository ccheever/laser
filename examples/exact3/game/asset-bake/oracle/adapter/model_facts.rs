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
        let [max_axis,dist]=extra.map(f32::from_bits);
        let height=ext[1];
        let mut faults=Vec::new();
        if failed&1!=0{
            faults.push(Fault::new("A-fit",format!("{path}: has {} triangles, exceeding fit contract max {}",facts.triangles,self.max_triangles.unwrap()),"decimate the mesh or raise max_triangles in the fit contract"));
        }
        if failed&2!=0{
            faults.push(Fault::new("A-fit",format!("{path}: height {height:.4} m is below fit contract min {:.4} m",self.min_height_m.unwrap()),"export in metres or run static normalization"));
        }
        if failed&4!=0{
            faults.push(Fault::new("A-fit",format!("{path}: height {height:.4} m exceeds fit contract max {:.4} m",self.max_height_m.unwrap()),"export in metres (check cm-to-m scale) or run static normalization"));
        }
        if failed&8!=0{
            faults.push(Fault::new("A-fit",format!("{path}: max extent {max_axis:.4} m exceeds fit contract max {:.4} m",self.max_extent_m.unwrap()),"rescale the model to metres"));
        }
        if failed&16!=0{
            faults.push(Fault::new("A-fit",format!("{path}: foot pivot offset ({:.4}, {:.4}, {:.4}) m (distance {dist:.4} m) exceeds max {:.4} m",off[0],off[1],off[2],self.max_foot_pivot_offset_m.unwrap()),"re-center the model on its base or run normalize_static_record"));
        }
        Err(faults)
    }
}

fn model_error(code:u32,bytes:&[u8],scale:f32)->Fault{
    let variants=["Short","Magic","Kind","Version","Field","Empty","Overflow","Length","Grid","Rect","Samples","Order","Place","Palette","Index","Digest","Unlike","Absent","Bound","UnsupportedEncoding"];
    let (message,fix)=match code{
        1=>("bytes are not a valid EXAR model record".into(),"bake the glTF model first"),
        2=>(format!("normalization scale {scale} must be finite and positive"),"pass a positive finite metre scale"),
        3=>("cannot vertex-normalize an animated or skinned model (EXAR v2)".into(),"normalize the rig in its source asset so inverse-bind matrices stay aligned"),
        820..=839=>{
            let kind=if bytes[5]==2{"animated"}else{"rigid"};
            (format!("{kind} model record invalid: {}",variants[(code-820)as usize]),"re-bake the glTF asset")
        }
        1820..=1839=>(format!("normalized model failed validation: {}",variants[(code-1820)as usize]),"inspect source vertex positions for extreme ranges"),
        _=>unreachable!(),
    };
    Fault::new("A-fit",message,fix)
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
