fn capture(unsettled:bool,numeric:bool,name:&str)->bool {
    lower_abi::web_lower_capture_thunk(unsettled,numeric,name.as_bytes()).unwrap()
}
fn reuse(rows:&[u32],id:u32)->bool {
    lower_abi::web_lower_reused(rows,id).unwrap()
}
fn constant_flags(bits:u32)->u32 {lower_abi::web_lower_constant(bits).unwrap()}
fn id_flags(bits:u32)->u32 {lower_abi::web_lower_id_text(bits).unwrap()}
fn navigation(ok:bool,errors:usize,forwards:Option<bool>)->bool {
    lower_abi::web_lower_navigation_hints(ok,errors.try_into().unwrap(),forwards.map_or(0,|x|1+x as u32)).unwrap()
}
fn hint_delta(rows:&[u32],root:u32,text:&str)->Vec<String>{
    let mut ids=vec![0;rows.len()/2];
    let n=lower_abi::web_lower_hint_values(rows,root,text.as_bytes(),&mut ids).unwrap();
    ids[..usize::try_from(n).unwrap()*2].chunks_exact(2).map(|s|{
        let i=s[0] as usize;
        text[i..i+s[1] as usize].to_owned()
    }).collect()
}
