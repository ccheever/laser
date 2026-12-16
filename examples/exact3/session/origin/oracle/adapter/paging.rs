// Valid UTF-8 is guaranteed by read_to_string. A page may end inside a
// scalar. K consumes bytes and asks for the suffix of an unfinished escape.
fn paged_id(text:&[u8],compiled:&[u8],width:usize)->(u32,Vec<u8>) {
    let mut page=SesOriginPage::default();
    let mut stack=[0;135];
    let mut bytes=vec![0; text.len().min(width).max(128)];
    let mut start=0;
    let mut id=Vec::new();
    loop {
        let left=&text[start..];
        let part=&left[..left.len().min(width)];
        let status=ses_origin_page(&mut page,&mut stack,part,part.len()==left.len(),&mut bytes).unwrap();
        if status>=16 {
            let n=ses_origin_location(status,page.lines+1,page.column,&mut bytes).unwrap();
            assert!(n>=0);
            bytes.truncate(n as usize);
            return (26,bytes)
        }
        if page.reset!=0 {id.clear()}
        id.extend_from_slice(&bytes[..page.emitted as usize]);
        if status==0 {break}
        assert!(page.at>0);
        start+=page.at as usize;
    }
    let mut result=ses_origin_identity(&id[..id.len().min(width)],&compiled[..compiled.len().min(width)]).unwrap();
    for at in (width..id.len().max(compiled.len())).step_by(width) {
        if result!=0 {break}
        let a=&id[at.min(id.len())..];
        let b=&compiled[at.min(compiled.len())..];
        if a.is_empty() || b.is_empty() {result=2;break}
        result=ses_origin_identity(&a[..a.len().min(width)],&b[..b.len().min(width)]).unwrap();
    }
    match result {0=>(0,id),1=>(1,id),2=>(16,id),_=>unreachable!()}
}
