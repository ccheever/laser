impl Entries {
    pub(super) fn contains(&self,id:&u64)->bool {
        ce_bindings::ce_projection_find_visit(&self.visits,*id).unwrap()>>32!=0
    }
    pub(super) fn at(&self,id:u64)->Option<&ce_bindings::CeRoutesVisit> {
        let index=ce_bindings::ce_projection_find_visit(&self.visits,id).unwrap() as u32;
        self.visits.get(index.checked_sub(1)? as usize)
    }
    pub(super) fn projected(&self,keys:&[u64])->Rows<Entry>{
        let mut work=vec![0;3*self.visits.len()];
        let mut out=vec![0;4*self.visits.len()];
        assert!(ce_bindings::ce_projection_visits(&self.visits,&self.state,&self.lengths,
            self.pool.len() as u32,keys,&mut work,&mut out).unwrap());
        self.visits.iter().zip(out.chunks_exact(4)).map(|(v,r)|{
            let bytes=&self.pool[r[0] as usize..r[0] as usize+r[1] as usize];
            #[allow(unused_mut)]
            let mut row=Entry::new(v.id,r[2],r[3],v.order,v.presentation,v.route,v.group,v.column);
            #[cfg(exact_native)]
            {row.presented_stack=v.stack;}
            (v.id,(row,String::from_utf8(bytes.to_vec()).unwrap()))
        }).collect()
    }
}
