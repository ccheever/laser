fn lookup_input<'a>(json: &'a Json, refs: &mut Vec<&'a Json>) -> String {
    fn visit<'a>(v: &'a Json, refs: &mut Vec<&'a Json>) {
        refs.push(v);
        match v {
            Json::Array(values) => values.iter().for_each(|v| visit(v, refs)),
            Json::Object(values) => values.values().for_each(|v| visit(v, refs)),
            _ => (),
        }
    }
    visit(json,refs);
    let mut events=Vec::new();
    crate::wire::tape(&mut events,json);
    crate::wire::write_tape(&events,0).unwrap().0
}

/// Borrow the input at the node selected by the K pointer reader.
pub fn pointer<'a>(json: &'a Json, pointer: &str) -> Option<&'a Json> {
    let mut nodes=vec![];
    let raw=lookup_input(json,&mut nodes);
    let id=seam_k::seam_fetch_template_lookup(raw.as_bytes(),pointer.as_bytes(),false,&mut []).unwrap();
    nodes.get(id as usize).copied()
}

/// Decode the first error message and extension code from the K result.
pub fn graphql_error(json: &Json) -> Option<(String,String)> {
    let raw=lookup_input(json,&mut vec![]);
    let mut dst=vec![0;raw.len()+32];
    let result=seam_k::seam_fetch_template_lookup(raw.as_bytes(),&[],true,&mut dst).unwrap();
    if result==u64::MAX{return None}
    let n=(result>>32) as usize;
    let end=(result & 0xffff_ffff) as usize;
    Some((String::from_utf8(dst[..n].into()).unwrap(),String::from_utf8(dst[n..end].into()).unwrap()))
}
