use crate::ffi;

#[derive(Default)]
pub struct Batches{
    rows:Vec<u32>,
    scratch:Vec<u32>,
    result:Vec<u32>,
    order:Vec<usize>,
    #[cfg(test)]
    pub(crate) seed_extra_traversal:bool,
    #[cfg(test)]
    seed_work:u64,
}

impl Batches{
    pub fn colour(&mut self,bodies:usize,rows:impl ExactSizeIterator<Item=(usize,[Option<usize>;2])>+Clone){
        let n=u32::try_from(rows.len()).unwrap();
        let bodies=u32::try_from(bodies).unwrap();
        self.rows.clear();
        #[cfg(test)] {
            self.seed_work=0;
            if self.seed_extra_traversal{
                for _ in rows.clone(){self.seed_work+=1;}
            }
        }
        for (r,[a,b]) in rows{
            let endpoint=|id:Option<usize>|id.map_or(u32::MAX,|v|u32::try_from(v).unwrap());
            self.rows.extend([u32::try_from(r).unwrap(),endpoint(a),endpoint(b)]);
        }
        self.scratch.resize(ffi::pc_batch_scratch(bodies,n).unwrap() as usize,0);
        self.result.resize(ffi::pc_batch_storage(n).unwrap() as usize,0);
        assert_eq!(ffi::pc_colour(bodies,n,&self.rows,&mut self.scratch,&mut self.result).unwrap(),0);
        self.order.clear();
        self.order.extend(self.result[3..3+n as usize].iter().map(|&i|i as usize));
    }
    pub fn len(&self)->usize{self.result.first().copied().unwrap_or(0) as usize}
    pub fn is_empty(&self)->bool{self.len()==0}
    pub fn order(&self)->&[usize]{&self.order}
    pub fn batch(&self,k:usize)->&[usize]{
        assert!(k<self.len());
        let at=3+self.order.len()+k;
        &self.order[self.result[at] as usize..self.result[at+1] as usize]
    }
    pub fn held_bytes(&self)->usize{
        ffi::pc_batch_held((self.rows.capacity()+self.scratch.capacity()+self.result.capacity()) as u64,
            self.order.capacity() as u64,core::mem::size_of::<usize>() as u64).unwrap() as usize
    }
    pub fn work(&self)->u64{
        let v=self.result.get(1..3).map_or(0,|w|(w[0] as u64)|((w[1] as u64)<<32));
        #[cfg(test)]
        return v+self.seed_work;
        #[cfg(not(test))]
        v
    }
}
#[cfg(test)]
#[path = "../tests/unit/batches.rs"]
mod tests;
