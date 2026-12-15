use crate::pack::Pack;
fn origin(url:&str)->Result<String,String>{grant(url,false)}
fn grant(url:&str, serving:bool)->Result<String,String>{
    let mut dst=vec![0;url.len()+256];
    let r=cl_ffi::cl_sources_grant(url.as_bytes(),serving,&mut dst).unwrap();
    let value=String::from_utf8(dst[..r as u32 as usize].to_vec()).unwrap();
    match r>>32 {0=>Ok(value),1=>Err(value),_=>unreachable!()}
}
fn pointer_ok(p:&str)->bool{cl_ffi::cl_sources_pointer_ok(p.as_bytes()).unwrap()}
fn expressions(s:&str)->Result<Vec<&str>,String>{
    let mut dst=vec![0;s.len()];
    let r=cl_ffi::cl_sources_expressions(s.as_bytes(),&mut dst).unwrap();
    match r>>32 {
        0=>Ok(dst[..r as u32 as usize].chunks_exact(2).map(|p|&s[p[0] as usize..(p[0]+p[1]) as usize]).collect()),
        1=>Err("a `{` opens an expression that never closes".into()),
        2=>Err("a `}` closes no expression".into()),
        _=>unreachable!()
    }
}
/// Borrow every kept secret and the span of its header.
pub fn header_secrets(decl:&SourceDecl)->impl Iterator<Item=(&str,Span)> {
    let mut p=Pack::default();
    p.lines(decl);
    let mut dst=vec![0;p.data.len()];
    let n=cl_ffi::cl_header_secrets(&p.data,&p.rows,&mut dst).unwrap();
    dst[..n as usize].chunks_exact(3).map(|r|{
        let line=&decl.lines[r[0] as usize];
        let at=r[1]-p.rows[r[0] as usize*16+8];
        let (Bare(s)|Quoted(s))=&line.words[1] else {unreachable!()};
        (&s[at as usize..(at+r[2]) as usize],line.span)
    }).collect::<Vec<_>>().into_iter()
}
/// Find the first use of a source in lexical statement order.
pub fn send_using(body:&[Stmt],name:&str,commands:bool)->Option<Span>{
    let mut p=Pack::default();
    p.statements(body);
    let hit=cl_ffi::cl_send_using(&p.data,&p.rows,name.as_bytes(),commands).unwrap();
    p.spans.get(hit as usize).copied()
}
