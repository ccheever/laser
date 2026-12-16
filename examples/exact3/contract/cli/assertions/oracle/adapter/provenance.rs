struct PathLoans<'a> {
    root:&'a [u8],
    bytes:Vec<u8>,
    ends:Vec<u32>,
}
impl<'a> PathLoans<'a> {
    fn new(sources:&crate::sources::Sources,root:&'a Path)->Self {
        let mut bytes=Vec::new();
        let mut ends=Vec::new();
        for path in sources.paths() {
            bytes.extend_from_slice(path.as_os_str().as_encoded_bytes());
            ends.push(bytes.len().try_into().unwrap());
        }
        Self{root:root.as_os_str().as_encoded_bytes(),bytes,ends}
    }
}
fn attach_span(obj:&mut serde_json::Value,span:Span,prov:Option<&PathLoans<'_>>) {
    let (root,paths,ends):(&[u8],&[u8],&[u32])=match prov {
        Some(p)=>(p.root,&p.bytes,&p.ends),
        None=>(&[],&[],&[]),
    };
    let mut loc=[0;5];
    let mut dst=vec![0;(paths.len()*3).min(u32::MAX as usize)];
    assert!(cli_k::cli_span_label(prov.is_some(),span.source_id,span.line,span.col,span.end_col,
        root,paths,ends,&mut loc,&mut dst).unwrap());
    if loc[0]!=u32::MAX {
        dst.truncate(loc[4] as usize);
        obj["file"]=serde_json::Value::String(String::from_utf8(dst).unwrap());
    }
    obj["line"]=loc[1].into();
    obj["col"]=loc[2].into();
    obj["end_col"]=loc[3].into();
}
