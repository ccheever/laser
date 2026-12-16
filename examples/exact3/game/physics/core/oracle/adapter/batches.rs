use crate::ffi;

pub struct Batches{
    rows:Vec<u32>,
    scratch:Vec<u32>,
    result:Vec<u32>,
    order:Vec<usize>,
    #[cfg(test)]
    pub(crate) seed_extra_traversal:bool,
    state:ffi::PcBatches,
}

impl Default for Batches{
    fn default()->Self{
        Self{rows:vec![],scratch:vec![],result:vec![],order:vec![],
            #[cfg(test)] seed_extra_traversal:false,state:ffi::pc_batches_new().unwrap()}
    }
}
impl Batches{
    pub fn colour(&mut self,bodies:usize,rows:impl ExactSizeIterator<Item=(usize,[Option<usize>;2])>+Clone){
        let n=u32::try_from(rows.len()).unwrap();
        let bodies=u32::try_from(bodies).unwrap();
        #[cfg(test)] let seed=self.seed_extra_traversal;
        #[cfg(not(test))] let seed=false;
        self.rows.resize(ffi::pc_batch_input(n).unwrap() as usize,0);
        let mut packed=self.rows.chunks_exact_mut(3);
        for (r,[a,b]) in rows{
            let endpoint=|id:Option<usize>|id.map_or(u32::MAX,|v|{
                let id=u32::try_from(v).unwrap();
                assert_ne!(id,u32::MAX,"body index out of bounds");
                id
            });
            packed.next().unwrap().copy_from_slice(&[u32::try_from(r).unwrap(),endpoint(a),endpoint(b)]);
        }
        assert!(packed.next().is_none() && packed.into_remainder().is_empty());
        let size=u32::try_from(ffi::pc_batch_scratch(bodies,n).unwrap()).unwrap();
        self.scratch.resize(size as usize,0);
        self.result.resize(ffi::pc_batch_storage(n).unwrap() as usize,0);
        assert_eq!(ffi::pc_colour(seed,bodies,n,&self.rows,&mut self.scratch,&mut self.result).unwrap(),0);
        self.state=ffi::pc_batch_publish(&self.state,bodies,n,&self.result).unwrap();
        self.order.clear();
        self.order.extend(self.result[3..3+n as usize].iter().map(|&i|i as usize));
    }
    pub fn len(&self)->usize{self.state.count as usize}
    pub fn is_empty(&self)->bool{ffi::pc_batch_empty(&self.state).unwrap()}
    pub fn order(&self)->&[usize]{&self.order}
    pub fn batch(&self,k:usize)->&[usize]{
        let r=ffi::pc_batch_range(&self.state,&self.result,k.try_into().unwrap()).unwrap();
        assert_ne!(r,u64::MAX,"batch index out of bounds");
        &self.order[(r>>32) as usize..r as u32 as usize]
    }
    pub fn held_bytes(&self)->usize{
        ffi::pc_batch_bytes(&self.state,core::mem::size_of::<usize>() as u64).unwrap() as usize
    }
    pub fn work(&self)->u64{self.state.work}
}
#[cfg(test)]
#[path = "../tests/unit/batches.rs"]
mod tests;
