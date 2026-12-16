    let mut extra_count=0;
    let extra_names=refs::list(&theirs.2);
    let incoming_names=extra_names.iter().map(String::as_str).collect::<Vec<_>>();
    let lookup=crate::export_dials::directory(&contexts.iter().map(|(n,..)|n.as_str()).collect::<Vec<_>>(),&incoming_names,false);
    for (c,id) in incoming_names.into_iter().zip(lookup){
        if id==0{
            extra_count+=1;
            let raw=refs::receive(|dst|laser_forma::forma_export_extra(dst).unwrap());
            unmapped.push(Unmapped{block:c.into(),name:c.into(),value:String::new(),why:String::from_utf8(raw).unwrap(),token:None})
        }
    }
