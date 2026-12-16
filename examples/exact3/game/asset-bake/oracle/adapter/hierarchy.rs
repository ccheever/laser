pub(crate) fn node_rows(json:&Json,animated:bool)->Result<Vec<u32>>{
    let Json(t,text)=json;
    let mut s=[0;3];
    let (mut pos,mut stack,mut rows)=(Vec::new(),Vec::new(),Vec::new());
    loop{
        match ab_bridge::ab_nodes(t,text,animated,&mut s,&mut pos,&mut stack,&mut rows).unwrap(){
            0=>break,
            252=>{pos.resize(s[0]as usize,0);stack.resize(s[2]as usize*2,0);rows.resize(s[0]as usize*37,0);}
            c=>return Err(MODEL_ERRORS[c as usize]),
        }
    }
    rows.truncate(s[1]as usize*37);
    Ok(rows)
}
