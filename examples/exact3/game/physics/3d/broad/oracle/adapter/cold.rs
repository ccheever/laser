pub(crate) struct KColdNeighbors {
    page: kp::P3ColdPage,
    ids: Vec<u32>,
}
impl Default for KColdNeighbors {
    fn default()->Self {Self{page:kp::p3_cold_empty().unwrap(),ids:vec![]}}
}
impl KColdNeighbors {
    pub fn reset(&mut self){self.page=kp::p3_cold_empty().unwrap();}
}
impl Derived {
    pub fn cold_candidate(&self,start:Pair,upper:EntityKey,neighbors:&mut KColdNeighbors,
        #[cfg(test)] (visits, listed): (&mut usize, &mut usize),
    )->Option<(Pair,[usize;2],Option<u32>)>{
        #[cfg(test)]
        let seed=self.cold_seed==1;
        #[cfg(not(test))]
        let seed=false;
        let source=self.get(start.low.index);
        let mut page=kp::p3_cold_open(&neighbors.page,pack_key(start.low),
            source.is_some(),source.map_or(0,|p|pack_key(p.id))).unwrap();
        if page.phase==0{return None;}
        let low=source.unwrap();
        let bound=self.cold_bound(low);
        let a=k_proxy(low,bound);
        let lookup=|j|{
            let p=self.get(j);
            let row=p.map_or(a,|q|k_proxy(q,self.cold_bound(q)));
            (p,row)
        };
        if page.phase==1 {
            self.tree.query(bound,|j|{
                let (p,b)=lookup(j);
                if page.count as usize==neighbors.ids.len(){neighbors.ids.push(0);}
                page=kp::p3_cold_feed(&page,&a,&b,upper.index,p.is_some(),seed,&mut neighbors.ids).unwrap();
                assert_eq!(page.phase,1);
            });
            page=kp::p3_cold_close(&page,&mut neighbors.ids).unwrap();
        }
        assert_eq!(page.phase,2);
        neighbors.page=page;
        let pick=kp::p3_cold_seek(&page,&neighbors.ids,start.high.index).unwrap();
        #[cfg(test)]
        {
            *listed+=page.listed as usize;
            if pick.found==0{*visits+=1;}
        }
        if pick.found==0{return None;}
        let (p,b)=lookup(pick.index);
        let result=kp::p3_cold_result(pick.index,&a,&b,p.is_some(),seed,
            low.placed.len() as u64,p.map_or(0,|q|q.placed.len() as u64)).unwrap();
        #[cfg(test)]
        {*visits+=result.visits as usize;}
        let high=EntityKey{index:result.high as u32,generation:(result.high>>32) as u32};
        Some((Pair{low:start.low,high},[result.rows as usize,result.columns as usize],
            (pick.more==1).then_some(pick.following)))
    }
}
