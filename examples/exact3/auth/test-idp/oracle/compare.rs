// The provider runs with the fixture's deterministic deny account. No entropy
// masking is needed to compare the whole redirect or error document.
include!(concat!(env!("K_ABI"), "/auth.rs"));
use exact_auth_test_idp::{FaultConfig, IdpConfig, Served};
#[path="../src/protocol.rs"] mod protocol;
mod wire {include!(concat!(env!("K_WORK"),"/cursor.rs"));}
include!(concat!(env!("K_WORK"),"/flags.rs"));
struct Rng(u64);
impl Rng {
    fn next(&mut self, n:usize)->usize {
        self.0=self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
        (self.0>>32) as usize%n
    }
    fn pick<'a>(&mut self, list:&[&'a str])->&'a str {list[self.next(list.len())]}
}
fn cli(r:&mut Rng, i:usize){
    let mut v=vec![];
    for _ in 0..1+r.next(5){
        let arg=r.pick(&["--wrong-state","--wrong-iss","--access-denied","--http-500-token","--malformed-token-json","--expired-token","--account","--port","--port","--port","--account","--","--f",""]);
        v.push(arg.to_string());
        if (arg=="--port" || arg=="--account") && r.next(10)!=0 {
            v.push(if r.next(2)==0 {r.next(70000).to_string()}else{r.pick(&["","+0","-1","65536","65535","0","--port"," 0","alice","λ","deny","\0","18446744073709551616"]).into()});
        }
    }
    let rust=flags(v.clone().into_iter()).map_err(|e|e.to_string());
    let mut st=[0;3];
    let mut account=None;
    let k=loop {
        let mut result=None;
        for a in v.iter().map(Some).chain([None]){
            let s=a.map_or(&[][..], |x|x.as_bytes());
            let code=ffi::id_arg(&mut st,s,a.is_none()).unwrap();
            match code {
                0=>continue,1=>account=a.cloned(),2=>{result=Some(Ok((st[1] as u16,account.take(),st[2])));break;}
                _=>{let mut buf=[0;256];let n=ffi::id_diagnostic(code,st[0],s,&mut buf).unwrap();
                    result=Some(Err(String::from_utf8(buf[..n as usize].to_vec()).unwrap()));break;}
            }
        }
        break result.unwrap();
    };
    assert_eq!(rust,k,"cli {i} {v:?}");
}
fn head(r:&mut Rng,i:usize) -> bool {
    let method=r.pick(&["POST","GET","GET","PUT","X-0","!","A",""]);
    let uri=r.pick(&["/","/a?b=%ff","/oauth/token","/oauth/authorize","/λ","/a b","//","*","x"]);
    let v=r.pick(&["1.0","1.1","1.1","1.1","2.0"]);
    let name=r.pick(&["Content-Length","content-length","Transfer-Encoding","Authorization","Content-Type","X","X-Test","x 0"]);
    let val=r.pick(&["","0","+0","1","3","16384","16385","-1","42"," \t3","Bearer xyz","Bearer ","Bearer x  ","application/x-www-form-urlencoded; charset=utf-8","λ","0000","\t"]);
    let mut s=format!("{method} {uri} HTTP/{v}\r\n{name}: {val}\r\n").into_bytes();
    let more=r.pick(&["","X: y\r\n","Content-Length: 0\r\n","Authorization: Bearer x\r\n","Content-Type: application/x-www-form-urlencoded\r\n","X:Y\n","\r\n"]);
    s.extend(more.as_bytes());
    if i%2000<3 {for _ in 0..30+i%3 {s.extend(b"X: y\r\n");}}
    s.extend(b"\r\n");
    if i%4000==0 {s.resize(s.len()+16384,b'a');} else {s.extend(b"a=1");}
    let p=r.next(s.len());
    match r.next(8) {
        0=>s[p]=(i%256) as u8,
        1=>s.truncate(p),
        2=>s.insert(p,r.next(256) as u8),
        3=>{s.remove(p);}
        _=>{}
    }
    let rust=wire::read_request(&s);
    let mut spans=[0;10];
    let code=ffi::id_read(&s,&mut spans,true,true).unwrap();
    assert_eq!(rust.is_some(),code==0,"head {i} {s:?} K={code}");
    if let Some(a)=rust {
        let part=|j:usize|&s[spans[j] as usize..spans[j+1] as usize];
        assert_eq!((a.method.as_bytes(),a.target.as_bytes(),a.bearer.as_deref().unwrap_or("").as_bytes(),a.form.as_deref()),(part(0),part(2),part(4),(spans[8]!=0).then(||part(6))),"head {i} {s:?}");
    }
    code==0
}
fn main(){
    let mut r=Rng(20261215);
    let mut accepted=0;
    let mut heads=0;
    let mut cfg=vec![1,8,0,0,0];
    cfg.extend(b"http://x");
    let mut db=vec![0;200000];
    let mut out=vec![0;600000];
    let mut saved=[0;256];
    let mut initial=[0;20];
    assert!(ffi::id_config(&mut initial,&cfg,0,0,3).unwrap());
    let mut total=0;
    for i in 0..1_100_000 {
        let scheme=r.pick(&["http","HTTP","http","notes","notes","NOTES","notes","notes","https","file"]);
        let host=if scheme.eq_ignore_ascii_case("http") {
            r.pick(&["127.0.0.1","127.0.0.1.","127.0.0.1%2e","127.0.0.1。","127.0.0.1..","127.0.0.1\u{200b}","[::1]","localhost","LOCALHOST","localhost.","127.1","[::2]","localhost@x"])
        }else{r.pick(&["h","h","","",":@","@","u:p@h","@h",":@h","a b","[::1]","[::ffff:127.0.0.1]","λ","foo%20","a|b"])};
        let port=r.pick(&["","","","","",":",":0",":80",":65535",":65536",":0080",":-1"]);
        let mut uri=format!("{scheme}://{host}{port}");
        if r.next(6)==0 {uri=format!("{scheme}:{}",r.pick(&["","abc","a b","x:y","λ"]));}
        for _ in 0..r.next(6){
            uri.push('/');
            uri.push_str(r.pick(&["","a","b","..","..",".","%2e%2e","%2E.","C:","D|","c:","1:","λ","a b","a^","{}","%2f","%","x:y","a|b"]));
        }
        uri.push_str(r.pick(&["","","","?","?a","?x=&","?code=0","?%69ss","?x='","?q=λ","?a+b","?error","?y&z","?x=%ff","#","\\","\t"]));
        // Every 4000th URI exceeds the 16384-byte wire limit on a direct call (A5).
        if i%4000==0 {uri.push_str(&"a".repeat(17000));}
        let escaped:String=url::form_urlencoded::byte_serialize(uri.as_bytes()).collect();
        let target=format!("/oauth/authorize?client_id=x&response_type=code&redirect_uri={escaped}&state=s&code_challenge=E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM&code_challenge_method=S256&account=deny");
        let mut provider=protocol::Provider::new(IdpConfig::default(),"http://x".into()).unwrap();
        let answer=provider.respond(wire::Request{method:"GET".into(),target:target.clone(),form:None,bearer:None},FaultConfig::default());
        let status=answer.code();
        let body=match answer {wire::Response::Content(_,_,s)=>s,wire::Response::Redirect(s)=>s};
        let mut m=initial;
        let n=ffi::id_respond(&mut m,&mut db,&mut out,&mut saved,&cfg,b"GET",target.as_bytes(),b"",b"",b"",b"",b"",0,0).unwrap();
        if m[15]!=status as u64 || n!=body.len() as i64 || out[..n as usize]!=*body.as_bytes() {
            panic!("redirect {i} uri={uri:?} Rust={status} {body} K={} {n} {}",m[15],String::from_utf8_lossy(&out[..n.max(0) as usize]));
        }
        if status==302 {accepted+=1;}
        heads+=head(&mut r,i) as usize;
        cli(&mut r,i);
        total+=1;
    }
    println!("compared {total} {accepted} {heads}");
}
