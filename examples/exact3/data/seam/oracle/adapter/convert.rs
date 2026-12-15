
pub fn class(q:&Request)->u32 {
    seam_k::seam_request_class(flags(q),q.method.as_bytes(),q.url.as_bytes()).unwrap()
}
pub fn limit(q:&Request)->u32 {
    match q.http {HttpScheduling::Independent{max_response_bytes}=>max_response_bytes,_=>0}
}
pub fn reason(words:&'static [&'static str],id:u32)->Option<&'static str> {
    (id!=0).then(||words[id as usize])
}
pub fn text(n:usize,write:impl FnOnce(&mut [u8])->Result<u32,seam_k::LaserError>)->String {
    let mut b=vec![0;n];
    let count=write(&mut b).unwrap() as usize;
    assert!(count<=n);
    b.truncate(count);
    String::from_utf8(b).unwrap()
}
pub fn word(id:u32,write:fn(u32,&mut [u8])->Result<u32,seam_k::LaserError>,words:&'static str)->&'static str {
    let mut b=[0;32];
    let n=write(id,&mut b).unwrap() as usize;
    words.split_whitespace().find(|s|s.as_bytes()==&b[..n]).unwrap()
}
pub fn protocols(q:&Request)->Result<(),String> {
    let mut raw=Vec::new();
    let mut ends=Vec::new();
    for s in &q.protocols {
        raw.extend_from_slice(s.as_bytes());
        ends.push(raw.len().try_into().unwrap());
    }
    let status=seam_k::seam_request_socket_check(q.url.as_bytes(),&raw,&ends).unwrap();
    let i=(status>>32) as usize;
    match status as u32 {
        0=>Ok(()),
        1=>Err("exactProtocols: only a WebSocket stream takes protocols".into()),
        2=>Err(format!("invalid WebSocket protocol {:?}: expected a non-empty RFC 7230 token",q.protocols[i])),
        3=>Err(format!("duplicate WebSocket protocol {:?}",q.protocols[i])),
        _=>panic!("bad protocol loan"),
    }
}
