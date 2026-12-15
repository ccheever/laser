    pub fn document_head(&self, assets: &mut BTreeMap<String, Vec<u8>>) -> String {
        let (data,ends)=crate::kw::table(self.origins.iter().map(String::as_str));
        let mut order=vec![0;ends.len()];
        let head=crate::kw::text("preview_head",|dst| crate::kw::k::web_preview_document_head(
            &data,&ends,ends.len().try_into().unwrap(),0,self.live.into(),&mut order,dst));
        if !head.is_empty() && self.live {
            let js=crate::kw::text("preview_asset",crate::kw::k::web_preview_asset);
            assets.insert("exact-preview.mjs".into(),js.into_bytes());
        }
        head
    }
