    fn record(&mut self, paths:&[(u32,Aabb)]){
        let mut words=Vec::with_capacity(7*(self.paths.len()+paths.len()));
        for &(i,b) in self.paths.iter().chain(paths){
            words.push(i);
            for p in [b.min,b.max]{words.extend([p.x,p.y,p.z].map(f32::to_bits));}
        }
        let n=group_bridge::p3_window_record(&mut words,self.paths.len().try_into().unwrap(),self.indexed).unwrap();
        let vector=|s:&[u32]|V::new(f32::from_bits(s[0]),f32::from_bits(s[1]),f32::from_bits(s[2]));
        self.paths.clear();
        self.paths.extend(words[..7*n as usize].chunks_exact(7).map(|r|(r[0],Aabb{
            min:vector(&r[1..]),max:vector(&r[4..])
        })));
    }
