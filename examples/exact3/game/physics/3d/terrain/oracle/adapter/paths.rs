    fn record(&mut self, paths:&[(u32,Aabb)]){
        let keep=(self.paths.len()/7).try_into().unwrap();
        for &(i,b) in paths{
            self.paths.push(i);
            for p in [b.min,b.max]{self.paths.extend([p.x,p.y,p.z].map(f32::to_bits));}
        }
        let n=group_bridge::p3_window_record(&mut self.paths,keep,self.indexed).unwrap();
        assert_ne!(n,u32::MAX);
        self.paths.truncate(7*n as usize);
    }
    fn rediscovered(&mut self,pair:Pair,d:&Derived,slop:f32,sweeps:&[Sweep])->Option<bool>{
        let (g,field,other,low)=selection(&self.grids,d.body(pair.low)?,d.body(pair.high)?)?;
        let at=group_bridge::p3_window_path(&self.paths,other.id.index).unwrap();
        if at==u32::MAX{return Some(false);}
        let (_,bound)=decode_path(&self.paths[7*at as usize..]);
        let words=sweeps.iter().flat_map(|s|encode_key(s.0)).collect::<Vec<_>>();
        let [a,b]=[pair.low,pair.high].map(encode_id);
        let prev=self.extra.len();
        parts(g,&field.placed,bound,slop,|id|{
            let count=(self.extra.len()/3).try_into().unwrap();
            self.extra.extend([0;3]);
            let size=group_bridge::p3_window_discover(&words,&mut self.extra,count,a,b,low,id.try_into().unwrap()).unwrap();
            assert_ne!(size,u32::MAX);
            self.extra.truncate(3*size as usize);
        });
        Some(prev!=self.extra.len())
    }
}
fn decode_path(r:&[u32])->(u32,Aabb){
    let vector=|s:&[u32]|V::new(f32::from_bits(s[0]),f32::from_bits(s[1]),f32::from_bits(s[2]));
    (r[0],Aabb{min:vector(&r[1..]),max:vector(&r[4..])})
}
fn encode_id(id:EntityKey)->u64{u64::from(id.index)<<32|u64::from(id.generation)}
fn encode_key(k:ManifoldKey)->[u64;3]{
    [encode_id(k.low),encode_id(k.high),u64::from(k.low_subshape)<<32|u64::from(k.high_subshape)]
}
fn extras(keys:&[u64],pair:Pair,dst:&mut Vec<(usize,usize)>){
    let span=group_bridge::p3_window_extras(keys,encode_id(pair.low),encode_id(pair.high)).unwrap();
    for k in keys[3*span.start as usize..].chunks_exact(3).take(span.count as usize){
        dst.push(((k[2]>>32) as usize,k[2] as u32 as usize));
    }
}
