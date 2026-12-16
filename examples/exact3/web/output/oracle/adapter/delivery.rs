    let flat=web_output_k::file_map::flat(files);
    let wire=crate::output::with_space(flat.len()+canonical.len()+65536,|dst|
        web_output_k::web_output_delivery_map(&flat,&canonical,dst));
    let attached=web_output_k::file_map::unflat(&wire);
    #[cfg(any(test, debug_assertions))]
    {
        // Compare with independently exercised per-entry K interfaces.
        let (names,ends)=crate::output::pack(files.keys().map(String::as_str));
        let mut order=vec![0;ends.len()+2];
        let n=web_output_k::web_output_delivery_order(&names,&ends,&mut order).unwrap();
        order.truncate(usize::try_from(n).unwrap());
        let sources:Vec<_>=files.iter().collect();
        let entries:BTreeMap<_,_>=order.into_iter().map(|tag|{
            let (name,data)=sources.get(tag.wrapping_sub(2) as usize)
                .map_or((&[][..],&[][..]),|(k,v)|(k.as_bytes(),v.as_slice()));
            let mut key=vec![0;name.len().max(13)];
            let mut length=[0];
            let capacity=match tag {0=>canonical.len(),1=>65536,_=>data.len().saturating_add(128)};
            let value=crate::output::with_space(capacity,|dst|web_output_k::web_output_delivery_entry(
                tag,name,data,&canonical,&mut length,&mut key,dst));
            key.truncate(length[0] as usize);
            (String::from_utf8(key).unwrap(),value)
        }).collect();
        assert_eq!(attached,entries);
    }
    *files=attached;
}
