fn validation(mut emit:impl FnMut(&mut [u8])->i64)->Result<(),String>{
    let mut dst=vec![0;128];
    loop {
        match emit(&mut dst) {
            0=>return Ok(()),
            -1=>dst.resize(dst.len()*2,0),
            n=>{dst.truncate(usize::try_from(n).unwrap());return Err(String::from_utf8(dst).unwrap())}
        }
    }
}
fn spans_for<'a>(text:&mut Vec<u8>,values:impl Iterator<Item=&'a str>)->Vec<u32>{
    let mut rows=Vec::new();
    for s in values {
        rows.extend([u32::try_from(text.len()).unwrap(),s.len().try_into().unwrap()]);
        text.extend_from_slice(s.as_bytes());
    }
    rows
}
fn verify_header(artifact:&str,actual:&str,recipe:&str,expected:&str,closed:bool,unknown:&[String])->Result<(),String>{
    let mut text=Vec::new();
    let rows=spans_for(&mut text,unknown.iter().map(String::as_str));
    validation(|dst|lower_abi::web_lower_verify_header(artifact.as_bytes(),actual.as_bytes(),recipe.as_bytes(),expected.as_bytes(),closed,&text,&rows,dst).unwrap())
}
fn verify_bodies<'a>(rows:impl Iterator<Item=&'a str>,expected:impl Iterator<Item=&'a str>)->Result<(),String>{
    let mut text=Vec::new();
    let first=spans_for(&mut text,rows);
    let second=spans_for(&mut text,expected);
    validation(|dst|lower_abi::web_lower_verify_bodies(&text,&first,&second,dst).unwrap())
}
