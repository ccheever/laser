        let (store,rows)=super::string_pairs(integrity);
        let mut digest=vec![0;44];
        let markup=super::write_k(|dst|regions_k::web_regions_map(&store,&rows,url_module.unwrap_or_default().as_bytes(),
            url_module.is_some(),dst,&mut digest)).unwrap();
        Self{markup,digest:String::from_utf8(digest).unwrap()}
