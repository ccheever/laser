pub(crate) fn read_packet(ty:&str,v:&Json,base:&Json,exact:&Json)->Json{
    let layers:&[Json]=v.as_array().map_or(std::slice::from_ref(v),|a|a.as_slice());
    let colours=if ty=="shadow"{layers.iter().map(|s|crate::import::dtcg::colour(&s["color"])).collect::<Vec<_>>()}else{vec![]};
    json!([ty,v,base,exact,colours])
}
// entry
pub(crate) fn read(ty:&str,v:&Json,base:&Json,exact:&Json)->Option<String>{
    let raw=crate::export::refs::tape(&read_packet(ty,v,base,exact));
    let out=crate::export::refs::receive(|dst|laser_forma::forma_export_read_kind(&raw,dst).unwrap());
    (out[0]!=0).then(||String::from_utf8(out[4..].to_owned()).unwrap())
}
