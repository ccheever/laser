pub(crate) fn nodes(json:&Json,animated:bool)->Result<Hierarchy>{
    let rows=node_rows(json,animated)?;
    let (mut nodes,mut worlds,mut sources)=(Vec::new(),Vec::new(),Vec::new());
    for r in rows.chunks_exact(37){
        nodes.push(Node{name:r[3]as u64|((r[4]as u64)<<32),parent:r[1],mesh:r[2],matrix:std::array::from_fn(|i|f32::from_bits(r[5+i]))});
        worlds.push(std::array::from_fn(|i|f32::from_bits(r[21+i])));
        sources.push(r[0]as usize);
    }
    Ok((nodes,worlds,sources))
}

fn node_rows(json:&Json,animated:bool)->Result<Vec<u32>>{
    let Json::Document(_,t,text)=json else{unreachable!()};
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
