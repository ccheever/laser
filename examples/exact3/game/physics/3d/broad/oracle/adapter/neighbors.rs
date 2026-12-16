    pub fn candidate(&self,p:&Proxy,j:u32,bound:Aabb)->Option<Pair>{
        #[cfg(test)]
        self.visit(1);
        let q=self.get(j)?;
        let pick=kp::p3_broad_select(&k_proxy(p,bound),&k_proxy(q,q.bound)).unwrap();
        let key=|x:u64|EntityKey{index:(x>>32) as u32,generation:x as u32};
        (pick.found==1).then(||Pair{low:key(pick.low),high:key(pick.high)})
    }
    pub fn neighbors(&self,id:u32,mode:u32,marked:impl Fn(u32)->bool,out:&mut Vec<Pair>){
        #[cfg(test)]
        self.visit(1);
        if let Some(p)=self.get(id){
            self.tree.query(p.bound,|j|{
                if kp::p3_broad_include(mode,id,j,marked(j)).unwrap(){
                    out.extend(self.candidate(p,j,p.bound));
                }
            });
        }
    }
