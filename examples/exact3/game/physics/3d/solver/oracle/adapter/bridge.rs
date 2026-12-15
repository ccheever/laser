use group_bridge as kg;
fn row_words(rows:&[Row])->Vec<u32>{
    rows.iter().flat_map(|r|{
        let k=r.key;
        let j=r.joint.map(EntityKey::from_entity).unwrap_or_default();
        [r.ids[0].try_into().unwrap(),r.ids[1].try_into().unwrap(),r.joint.is_some() as _,r.bucket as u32,
         k.low.index,k.low.generation,k.high.index,k.high.generation,k.low_subshape,k.high_subshape,j.index,j.generation]
    }).collect()
}
fn wide_bytes(rows:usize,bodies:usize)->u64{
    kg::p3_wide_bytes(rows as u64,bodies as u64).unwrap()
}
fn compute_islands(s:&mut SolverScratch){
    let dynamic:Vec<_>=s.bodies.iter().map(|b|b.dynamic() as u32).collect();
    let pairs:Vec<_>=s.rows.iter().map(|r|r.ids).chain(s.ccd.sweeps.iter().map(|s|s.1))
        .flatten().map(|i|u32::try_from(i).unwrap()).collect();
    let mut roots=vec![0;dynamic.len()];
    assert!(kg::p3_islands(&dynamic,&pairs,&mut roots).unwrap());
    s.roots.clear();
    s.roots.extend(roots.into_iter().map(|i|i as usize));
}
impl SolverScratch{
    fn order_projection(&mut self,room:u64,compare:bool)->u64{
        let dynamic:Vec<_>=self.bodies.iter().map(|b|b.dynamic() as u32).collect();
        let roots:Vec<_>=self.roots.iter().map(|&i|u32::try_from(i).unwrap()).collect();
        let rows=row_words(&self.rows);
        let n=self.rows.len();
        let mut sequence=vec![0;n];
        let capacity=(room/4).min(4096u64.max(dynamic.len() as u64)) as usize;
        let r=kg::p3_order_rows(&rows,&dynamic,&roots,room,compare,&mut vec![0;12*n],&mut vec![0;12*n],
            &mut vec![0;n],&mut vec![0;n],&mut vec![0;capacity],&mut vec![0;n],&mut sequence).unwrap();
        assert_ne!(r,u64::MAX);
        self.sequence.clear();
        self.sequence.extend(sequence.iter().map(|&v|v as usize));
        r
    }
    fn sort_rows(&mut self){self.order_projection(0,true);}
    fn order_rows(&mut self,room:u64)->u64{
        let charged=self.order_projection(room,false);
        #[cfg(any(test,physics_lanes_check))]
        if charged!=0{
            let counted=std::mem::take(&mut self.sequence);
            self.sort_rows();
            assert!(counted==self.sequence,"the counted row order differs from the sorted order");
        }
        charged
    }
    fn arrangement(&mut self,room:u64,forced:bool)->bool{
        let (n,b)=(self.rows.len(),self.bodies.len());
        let arms:Vec<_>=self.rolls.iter().map(|r|r.arm).collect();
        self.wide=kg::p3_wide(n as u64,b as u64,room,forced,&arms).unwrap();
        self.wide
    }
    fn form_groups(&mut self){
        let n=self.rows.len();
        let b:u32=self.bodies.len().try_into().unwrap();
        let order:Vec<_>=self.sequence.iter().map(|&i|u32::try_from(i).unwrap()).collect();
        let mut dst=vec![0;6*n];
        let mut batches=vec![0;kg::pc_batch_storage(n as u32).unwrap() as usize];
        let mut tmp=vec![0;kg::pc_batch_scratch(b,n as u32).unwrap() as usize];
        let count=kg::p3_solver_groups(&row_words(&self.rows),&order,b,&mut vec![0;3*n],&mut tmp,&mut batches,&mut dst).unwrap();
        assert_ne!(count,u32::MAX);
        #[cfg(test)]
        {self.solver_visits+=u64::from(batches[1])|(u64::from(batches[2])<<32);}
        self.groups.clear();
        self.groups.extend(dst.chunks_exact(6).take(count as usize).map(|g|Group{
            rows:std::array::from_fn(|j|g[j+2] as usize),len:g[0] as u8,lanes:g[0]>1,pack:g[1]}));
    }
    fn arrange(&mut self,room:u64)->bool{
        #[cfg(test)]
        {self.room=[room,wide_bytes(self.rows.len(),self.bodies.len())];}
        #[cfg(any(test,physics_lanes_check))]
        let forced=self.scalar;
        #[cfg(not(any(test,physics_lanes_check)))]
        let forced=false;
        if !self.arrangement(room,forced){return false;}
        self.batch_setups+=1;
        self.form_groups();
        true
    }
}
