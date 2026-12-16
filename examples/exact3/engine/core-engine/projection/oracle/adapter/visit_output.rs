impl Entries {
    pub(super) fn contains(&self,id:&u64)->bool {
        ce_bindings::ce_projection_find_visit(&self.rows.visits,*id).unwrap()>>32!=0
    }
    pub(super) fn at(&self,id:u64)->Option<&ce_bindings::CeRoutesVisit> {
        let index=ce_bindings::ce_projection_find_visit(&self.rows.visits,id).unwrap() as u32;
        self.rows.visits.get(index.checked_sub(1)? as usize)
    }
    pub(super) fn projected(&self,keys:&[u64])->Rows<Entry>{
        let mut work=vec![0;3*self.rows.visits.len()];
        let mut out=vec![0;4*self.rows.visits.len()];
        let lengths=self.rows.urls.iter().map(|s|s.count).collect::<Vec<_>>();
        assert!(ce_bindings::ce_projection_visits(&self.rows.visits,&self.state,&lengths,
            self.rows.text.len().try_into().unwrap(),keys,&mut work,&mut out).unwrap());
        self.rows.iter().zip(out.chunks_exact(4)).map(|((id,(mut row,url)),r)|{
            row.node=r[2];
            row.outlet=r[3];
            (*id,(row,String::from(url)))
        }).collect()
    }
}
