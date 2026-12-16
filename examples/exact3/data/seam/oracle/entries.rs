use super::*;

pub fn entries() {
    let text=r#"{"a":"value","b":false}"#;
    println!("unbase64 {:?}",encoding::unbase64("YQ=="));
    println!("loopback {:?}",auth::loopback_callback("http://127.0.0.1:1234/cb"));
    println!("field {:?}",encoding::field_str(text,"a"));
    println!("redacted {:?}",grants::redacted("https://user@example.org/x?token=secret"));
    for name in ["offline","timeout","refused","shape","storage","error","unknown"] {
        println!("failure {:?}",failure::FailureCode::from_name(name));
    }
    println!("codec {:?} {:?} {}",encoding::base64(b"\x00\xff"),encoding::after_key(text,"b"),encoding::num(-1.25));
    let mut out=String::from("n=");
    exact_num::Piece::push_to(&encoding::num(-1.25),&mut out);
    println!("piece {out}");
    let spec="secret.keep token user-presence optional\nsecret.keep key\nenv.launch MODE\nnet.fetch https://example.org";
    let g=grants::parse(spec).unwrap();
    println!("grants {:?} {:?} {:?}",g.secrets().collect::<Vec<_>>(),g.presence().collect::<Vec<_>>(),grants::launch_names(spec).collect::<Vec<_>>());
    for url in ["https://example.org","http://example.org"] {
        let request=Request::get(url);
        println!("request {:?} {:?}",request.idle_timeout_refusal(),grants::admitting_request(spec,&request));
    }
    for path in ["/a","/a/b","/ab"] { println!("path {}",listen::under(path,"/a")); }
    let mut store=Store::new("",[]);
    store.set_socket_open(vec![(1,2)]);
    for ticket in [1,2] { println!("socket {}",Socket::new(1,ticket).is_open(&store)); }
    let native=Native::default();
    native.host_call(Some(std::sync::Arc::new(|b|Ok(b.to_vec()))));
    for body in ["{}",r#"{"extension":"x","sync":"y"}"#] {
        println!("call {:?}",native.hosted_call().unwrap()(body.as_bytes()));
    }
    let session=auth::Session{url:"https://example.org/login".into(),callback:"app:/cb".into(),state:"st".into(),message:None,ephemeral:false};
    println!("auth {} {:?}",session.summary(),auth::query_pairs("a=b&c=%22").collect::<Vec<_>>());
    #[cfg(seam_overlay)]
    {
        Request::probe_socket();
        local_network::probe_states();
        store::probe_presence();
    }
    fetch::dag();
}

pub fn scale() {
    let session=auth::Session{url:"https://example.org/login".into(),callback:"app:/cb".into(),state:"st".into(),message:None,ephemeral:false};
    for n in [500,2000,5000] {
        let mut body=session.to_json();
        body.pop();
        for i in 0..n { write!(body,",\"k{i}\":1").unwrap(); }
        body.push('}');
        let start=std::time::Instant::now();
        assert!(!encoding::has_duplicate_top_level_key(&body));
        let unique=start.elapsed().as_nanos();
        let start=std::time::Instant::now();
        auth::Session::from_json(&body).unwrap();
        let session_ns=start.elapsed().as_nanos();
        body.pop();
        body.push_str(r#","\u006b0":2}"#);
        assert!(encoding::has_duplicate_top_level_key(&body));
        assert!(auth::Session::from_json(&body).is_err());
        println!("keys {n} {unique} {session_ns}");
    }
    for n in [2500,5000,10000,20000] {
        let mut spec=String::new();
        for i in 0..n { writeln!(spec,"net.fetch https://h{i}.example.com").unwrap(); }
        let start=std::time::Instant::now();
        grants::validate(&spec).unwrap();
        println!("lines {n} {}",start.elapsed().as_nanos());
        spec.push_str("net.fetch https://*.example.com/a*");
        assert_eq!(grants::validate(&spec).unwrap_err(),format!("line {}: {}",n+1,grants::validate("net.fetch https://*.example.com/a*").unwrap_err().strip_prefix("line 1: ").unwrap()));
    }
}
