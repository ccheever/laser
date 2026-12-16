pub fn is_own(text:&str)->bool{
    let tape=crate::import::read_json(text,false);
    tape[..4]==[0;4] && refs::receive(|dst|laser_forma::forma_export_context_map(&tape,dst).unwrap())[0]!=0
}
/// The design digest named by the export header.
pub fn digest(text:&str)->Option<String>{
    let tape=crate::import::read_json(text,false);
    if tape[..4]!=[0;4]{return None}
    let buf=refs::receive(|dst|laser_forma::forma_export_metadata(&tape,dst).unwrap());
    let mut v=crate::check_wire::View(&buf);
    (v.word()!=0).then(||v.text())
}
fn decoded(text:&str)->Result<Value,String>{
    let t=crate::import::read_json(text,false);
    if t[..4]==[0;4]{Ok(crate::import::json_at(&t,&mut 4))}
    else{Err(String::from_utf8(t[4..].to_vec()).unwrap())}
}
