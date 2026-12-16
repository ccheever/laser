    pub fn incidence(&mut self,k:ManifoldKey,live:bool){
        let n=kp::p3_adjacent_extent(self.adjacent.len().try_into().unwrap(),k.low.index,k.high.index,live).unwrap();
        self.adjacent.resize_with(n as usize,Vec::new);
        for id in [k.low.index,k.high.index]{
            let Some(list)=self.adjacent.get_mut(id as usize) else{continue};
            let input:Vec<_>=std::iter::once(&k).chain(list.iter()).flat_map(|x|[
                x.low.index,x.low.generation,x.high.index,x.high.generation,x.low_subshape,x.high_subshape]).collect();
            let mut out=vec![0;input.len()];
            let count=kp::p3_adjacent_update(id,list.len().try_into().unwrap(),live,&input,&mut out).unwrap();
            assert_ne!(count,u32::MAX);
            list.clear();
            list.extend(out[..count as usize*6].chunks_exact(6).map(|x|ManifoldKey{
                low:EntityKey{index:x[0],generation:x[1]},high:EntityKey{index:x[2],generation:x[3]},
                low_subshape:x[4],high_subshape:x[5]
            }));
        }
    }
