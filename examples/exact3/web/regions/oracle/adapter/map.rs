        let mut store=vec![];
        let mut rows=vec![];
        let values=serde_json::to_value(integrity).unwrap();
        for (key,value) in values.as_object().unwrap() {
            for field in [key.as_str(),value.as_str().unwrap()] {
                rows.extend([u32::try_from(store.len()).unwrap(),u32::try_from(field.len()).unwrap()]);
                store.extend_from_slice(field.as_bytes());
            }
        }
        let mut digest=vec![0;44];
        let markup=super::write_k(|dst|regions_k::web_regions_map(&store,&rows,url_module.unwrap_or_default().as_bytes(),
            url_module.is_some(),dst,&mut digest)).unwrap();
        Self{markup,digest:String::from_utf8(digest).unwrap()}
