pub(crate) fn value_range(all:&[String],a:&Attr,what:&str)->Result<(usize,usize),String>{
    let l=&all[a.span.line as usize-1];
    let v=a.value.span();
    let mut r=[0;2];
    match crate::fe::cli_value_range(l.as_bytes(),a.span.col-1,v.col-1,v.end_col-1,a.span.line==v.line,false,&mut r).unwrap(){
        2=>Ok((r[0] as usize,r[1] as usize)),
        -4=>Err(format!("{what} is written over more than one line: edit it by hand")),
        -5=>Err(format!("{what}: its parentheses close on another line: edit it by hand")),
        code=>panic!("bad K range {code}"),
    }
}
fn rewrite(line:&mut String,from:usize,close:usize,value:&str){
    let bytes=crate::fe_packet::write(line.len(),|dst|crate::fe::cli_edit(line.as_bytes(),value.as_bytes(),from.try_into().unwrap(),close.try_into().unwrap(),dst));
    *line=String::from_utf8(bytes).unwrap()
}
