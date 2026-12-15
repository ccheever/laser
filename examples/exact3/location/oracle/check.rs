mod trials;
use exact_location as loc;
mod k {
    include!(env!("LOC_BINDINGS"));
}
fn main() {
    let mut state = 0x918541a7_u32;
    for i in 0..10000 {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let n = if i < 8 { i } else { state };
        assert_eq!(k::loc_policy(n).unwrap(), loc::WindowPolicy::from_u32(n).as_u32());
    }
    println!("10000 policy conversions matched");
    urls();
    trials::check();
    trials::trees();
}

type Answer = Result<Option<String>, (u32, String, String)>;

fn read(a: &[u32], p: u32) -> String {
    if p == 0 { return String::new() }
    let i = p as usize;
    let bytes = a[i+1..][..a[i] as usize].iter().map(|&c| u8::try_from(c).unwrap()).collect();
    String::from_utf8(bytes).unwrap()
}

fn run(a: &mut [u32], op:u32, s:&[u8], name:&str, config:&[u8]) -> Answer {
    let p = k::loc_run(a,op,s,name.as_bytes(),config).unwrap();
    assert_eq!(a[1],0,"short workspace");
    if a[2]!=0 {return Err((a[2],read(a,a[3]),read(a,a[4])))}
    Ok((p!=0).then(|| read(a,p)))
}

fn answer(r:Result<String,loc::Refusal>)->Answer {
    r.map(Some).map_err(|e|(e.reason as u32+1,e.detail,e.fix.into()))
}

fn urls() {
    let mut a=vec![0u32;65536];
    let mut inputs:Vec<String>=["", ".", "..", "/a/..//b", "/a/%2e%2E///", "/doc?sort=a+b#?sort=c", "myapp:///posts/42", "file:///tmp/x", "HTTP://x/a?b=1#c", "myapp:foo", "%FF%E2%82x%00", " a\n\r\t ", "ä🧭", "https:/\\x?b#f"].into_iter().map(String::from).collect();
    let atoms=["%20","%2e","%","%C3","%AF","%FF","%00",".","..","/","?","#","=","&","\\"," ","\t","\0","\r","🧭","é","~","\u{7f}","sort","+","a","^","'","@","\u{1}","%EF%BF","%F0%9F"];
    let mut z=0x92bc4319u32;
    for i in 0..2048 {
        let mut s=String::from(["", "/", "myapp:", "http://", "/x?sort="][i%5]);
        for _ in 0..i%39 {
            z^=z<<13; z^=z>>17; z^=z<<5;
            s.push_str(atoms[z as usize%atoms.len()]);
        }
        inputs.push(s);
    }
    for s in &inputs {
        let expected=[Ok(Some(loc::url::canonical(s))),Ok(Some(loc::fragment_of(s))),Ok(Some(loc::encode_fragment(s))),Ok(Some(loc::location_of(s))),Ok(loc::protocol_location_of(s,"myapp","/open?q=%s")),Ok(Some(loc::encode_uri_component(s))),answer(loc::encode_route_segment(s)),Ok(loc::fragment_id(s)),Ok(Some(loc::decode_url(s,false))),Ok(Some(loc::decode_url(s,true))),Ok(Some(loc::search_param_url(s,"sort")))];
        for (op,want) in expected.into_iter().enumerate(){
            let name=if op==4 {"myapp"} else {"sort"};
            assert_eq!(run(&mut a,op as u32,s.as_bytes(),name,b"/open?q=%s"),want,"op {op} {s:?}");
        }
    }
    for template in ["//%s","/%s/%s","/%s#","%s","/none","/%s/.."] {
        assert_eq!(run(&mut a,4,b"MYAPP:x","myapp",template.as_bytes()),Ok(loc::protocol_location_of("MYAPP:x","myapp",template)));
    }
    let mut small=[0u32;40];
    k::loc_run(&mut small,5,b"abcd",b"",b"").unwrap();
    assert_eq!(small[1],1);
    assert_eq!(run(&mut a,5,b"abcd","",b""),Ok(Some("abcd".into())));
    assert_eq!(run(&mut a,5,&[0xc0,0x80],"",b"").unwrap_err().0,4);
    println!("{} URL comparisons matched",inputs.len()*11+6);
}
