fn baseline_for(incoming:&Value,kept:&[String],fresh:&str)->Result<String,String>{
    let s=refs::tape(incoming);
    let mut rows=vec![];
    for b in kept.iter().map(String::as_str).chain([fresh]){
        let t=crate::import::read_json(b,false);
        rows.extend(u32::try_from(t.len()).unwrap().to_le_bytes());
        rows.extend(t)
    }
    let buf=refs::receive(|dst|laser_forma::forma_export_baseline(&s,&rows,dst).unwrap());
    let mut v=crate::View(&buf);
    match v.word() as usize{
        0=>Err(String::from_utf8(v.0.to_owned()).unwrap()),
        i=>Ok(kept.get(i-1).map_or_else(||fresh.to_owned(),Clone::clone))
    }
}
