    pub fn document_head(&self, assets: &mut BTreeMap<String, Vec<u8>>) -> String {
        let (data,ends)=crate::kw::table(self.origins.iter().map(String::as_str));
        let mut order=vec![0;ends.len()];
        let head=crate::kw::text("preview_head",|dst| crate::kw::k::web_preview_document_head(
            &data,&ends,self.literals,self.bound.into(),self.live.into(),&mut order,dst));
        crate::kw::publication::preview(assets,&head,self.live);
        head
    }
