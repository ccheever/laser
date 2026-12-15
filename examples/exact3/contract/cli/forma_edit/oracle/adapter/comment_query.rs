fn commented(text:&str,k:&Key,removed:&[Key])->bool{
    let (names,attrs,batch)=comment_projection(text,k,removed);
    match crate::fe::cli_history_commented(text.as_bytes(),&names,&attrs,k.0.as_bytes(),k.1.as_bytes(),k.2.as_bytes(),&batch).unwrap(){
        1=>true,0=>false,n=>panic!("invalid K comment query {n}")
    }
}
