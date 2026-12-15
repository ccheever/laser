fn matches_request(a:&Request,b:&Request,bind:bool)->bool{
    let headers=|r:&Request|{
        let mut bytes=vec![];
        for (k,v) in &r.headers {
            for s in [k,v]{
                bytes.extend_from_slice(&(s.len() as u64).to_le_bytes());
                bytes.extend_from_slice(s.as_bytes());
            }
        }
        bytes
    };
    k::ios_request(bind,a.capability.ticket,b.capability.ticket,a.target.as_bytes(),
        a.method.as_bytes(),a.url.as_bytes(),&headers(a),&a.body,a.forced,b.target.as_bytes(),
        b.method.as_bytes(),b.url.as_bytes(),&headers(b),&b.body,b.forced).unwrap()
}
