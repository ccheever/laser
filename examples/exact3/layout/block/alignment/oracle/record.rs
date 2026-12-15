fn trace(r:Row,d:&[u32]){
    let mut result=[0;16];result[..d.len()].copy_from_slice(d);lb_native::record_packet(&r,&result)
}
fn observed(mut r:Row,s:&Alignment,f:&MeasuredBlockFrame,done:bool){
    let mut d=[0;16];
    d[1]=s.child as u32;d[2]=s.positioned as u32;
    if done{
        if r[11]!=0{r[9]=1;}
        d[6]=f.baselines.first.map_or(0,word);
        d[7]=f.baselines.last.map_or(0,word);
        d[8]=word(f.overflow.y);d[9]=word(f.overflow.height);
        d[10]=r[18];
    }else{
        d[11]=1;
        if d[1]!=r[2]{
            d[0]=1;d[3]=word(f.children.get(r[2] as usize).unwrap().offset.y)
        }else if d[2]!=r[4]{
            let x=&f.extras.as_deref().unwrap().pending_oof[r[4] as usize];
            d[0]=2;d[3]=word(x.static_position.y);
            if let Some(cb)=&x.containing_block{d[4]=1;d[5]=word(cb.padding_box.y);}
        }else{r[9]=2;d[0]=4;}
    }
    trace(r,&d);
}
