fn comment_projection(text:&str,k:&Key,removed:&[Key])->(Vec<u8>,Vec<u32>,Vec<u8>){
    let parsed=contract_syntax::parse(text).ok();
    let style=parsed.as_ref().and_then(|f|crate::fe_packet::FeKeys::style(f,&k.0));
    let (_,names,attrs)=history_projection(style);
    let mut batch=Vec::new();
    crate::fe_packet::pack(&mut batch,&json!(removed));
    (names,attrs,batch)
}
