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

fn diagnostic(reason:u32)->&'static str {
    match reason {
        21=>"lower-collection-next-parallel",27=>"source-remote-https",29|31=>"lower-collection-max-pages",
        30=>"lower-collection-next-method",32=>"lower-collection-next-pointer",33=>"lower-collection-next-overlap",
        34|35=>"lower-collection-next-query",36=>"lower-collection-next-offset",37=>"lower-collection-next",
        1..=20|22..=26|28|38=>"source-line",_=>unreachable!()
    }
}
pub(crate) fn check(decl:&SourceDecl,params:&[Ty])->Result<Fetch,Vec<LowerError>>{
    let mut p=Pack::default();
    p.lines(decl);
    let at=p.rows.len();
    p.params(decl,params);
    let (lines,signature)=p.rows.split_at(at);
    let mut origin=vec![0;p.data.len()+256];
    let mut row=vec![0;16+decl.lines.len()];
    let mut errors=vec![0;4*(decl.lines.len()*2+8)];
    let count=cl_ffi::cl_sources_check(&p.data,lines,signature,decl.profile==SourceProfile::RemoteX3rs,&mut origin,&mut row,&mut errors).unwrap();
    if count!=0 {
        let mut msg=vec![0;512+2*p.data.len()+decl.name.len()+4*params.len()];
        return Err(errors[..count as usize*4].chunks_exact(4).map(|issue|{
            let n=cl_ffi::cl_sources_request_message(&p.data,lines,signature,decl.name.as_bytes(),&origin,issue,&mut msg).unwrap();
            fail(diagnostic(issue[0]),std::str::from_utf8(&msg[..n as usize]).unwrap().into(),decl.lines.get(issue[1] as usize).map_or(decl.span,|l|l.span))
        }).collect())
    }
    let text=|a:u32,b:u32|std::str::from_utf8(&p.data[a as usize..(a+b) as usize]).unwrap().to_string();
    let part=|i:usize|text(row[i],row[i+1]);
    let word=|i:u32,j:usize|{let a=i as usize*16+5+j*3;text(lines[a],lines[a+1])};
    let mut headers:Vec<_>=row[16..16+row[15] as usize].iter().map(|&i|(word(i,0),word(i,1))).collect();
    if row[14]!=0 {headers.push(("Accept".into(),"application/vnd.exact.x3rs+bin".into()))}
    let paging=(row[9]!=0).then(||Paging::new(row[10] as u16,(row[9]==2).then(||(word(row[11],1),word(row[11],3)))));
    Ok(Fetch{method:METHODS[(row[0]-1) as usize].into(),url:part(2),origin:std::str::from_utf8(&origin[..row[8] as usize]).unwrap().into(),
        params:decl.params.iter().map(|p|p.name.clone()).collect(),headers,body:["","json","graphql"][row[1] as usize],document:part(4),pointer:part(6),paging,
        secret:(row[12]!=u32::MAX).then(||part(12))})
}
