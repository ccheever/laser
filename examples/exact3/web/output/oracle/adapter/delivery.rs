    for (name,bytes) in files.iter_mut() {
        *bytes=crate::output::bytes(|dst|web_output_k::web_delivery_attach_prepared(name.as_bytes(),bytes,dst));
    }
    for i in 0..2 {
        let mut key=[0;14];
        let data=crate::output::bytes(|dst|web_output_k::web_output_delivery_file(i,&canonical,&mut key,dst));
        let name=std::str::from_utf8(&key).unwrap().trim_end_matches('\0');
        files.insert(name.into(),data);
    }
}
