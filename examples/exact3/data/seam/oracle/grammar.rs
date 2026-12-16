// Generate identical byte streams in the stock and integrated crates.
// The checker compares a digest per block, then replays the first
// differing block with all inputs and complete results visible.
use exact_data_seam::*;
use std::fmt::Write;
use std::hash::{DefaultHasher,Hash,Hasher};

fn round(i:u64, out:&mut String, verbose:bool) {
    let mut seed=0x256c_0edf_4b13_57ae ^ i.wrapping_mul(0x9e3779b97f4a7c15);
    let mut pick=|parts:&[&'static str]|{
        seed ^= seed<<13;seed ^= seed>>7;seed ^= seed<<17;
        parts[seed as usize % parts.len()]
    };
    let scheme=pick(&["https","https","HTTPS","http","wss"]);
    let label=pick(&["xn--zn7c","x\u{ad}n--zn7c","a\u{ad}b","xn--zca","bücher","host","foo","foo","f\too","fo\ro","*.foo",""]);
    let port=pick(&["","","",":0",":443",":65536",":x9"]);
    let end=pick(&["","","\t","\r","\x01","/a*","/","?x","#x"]);
    let start=pick(&["","","","\x01","\n"," "]);
    let user=match i%13 {0=>"@",1=>"x@",2=>"@@",_=>""};
    let host=format!("{user}{label}.h{i}.example");
    let grant=format!("{start}{scheme}://{host}{port}{end}");
    let line=format!("{} {grant}",if scheme=="wss" {"net.websocket"} else {"net.fetch"});
    let spec=format!("{line}{}",pick(&["","\n# test","\r\nsecret.keep key user-presence","\nenv.launch NAME","\nbad","\n"]));
    let url=format!("{start}{scheme}://{host}{port}/x{end}");
    let session=auth::Session{url:url.clone(),state:format!("s{i}"),callback:"app:/cb".into(),
        ephemeral:i%2==0,message:Some(pick(&["","message","雪","\r","\u{0}"]).into())};
    let body=session.to_json();
    let extra=pick(&["",r#","state":"again""#,r#","nested":[{},[]]"#,r#","message":false"#,r#","x":"\uD800""#]);
    let start_at=usize::from(i%7==0);
    let raw=format!("{}{extra}}}",&body[start_at..body.len()-1]);
    let query=format!("state=s{i}&code={}{}",pick(&["x","%ff","+","%00","%20","😀",""]),pick(&["","&code=two","&error=three","#f"]));
    let auth_grants=format!("auth.session {grant}\nauth.callback app:/cb");
    let socket=format!("{}{}",pick(&["","a",".",":","/","..","\0","雪"]),i);
    let path=format!("{}{}{}",pick(&["unix:/","unix:","unix://","unix:/../","/"]),socket,"a".repeat((i%108) as usize));
    let json=serde_json::json!({"a/b":[i,null,-1,3.5,true],"errors":[{"message":&socket,"extensions":{"code":&query}}]});
    let pointer=pick(&["","/a~1b/0","/a~1b/01","/a~1b/3","/a~1b/4","/errors/0/message","/errors/0/extensions/code","/a~1b/2","/errors/1","/a~1b/1"]);
    let template=format!("{socket}{}",pick(&["{a}","{secret:t}","{","}","{{a}}","{a}{b}"]));
    let draw=format!(r#"{{"lists":["{}"],"frame":{},"notes":["{i}"]}}"#,pick(&["","AA==","YQ","!!!","/w=="]),pick(&["true","false","null","0"]));
    let mut binary=format!(r#"{{"kind":"spawn","program":"{i}"}}"#).into_bytes();
    if i%3!=0 {binary.insert(0,i as u8);}
    if verbose {write!(out,"{i} {spec:?} {url:?} {raw:?} {query:?} {path:?} {json:?} {pointer:?} {template:?} {draw:?} {binary:?} ").unwrap();}
    macro_rules! capture { ($($x:expr),+ $(,)?) => { $(write!(out,"{}={:?} ",stringify!($x),$x).unwrap();)+ }; }
    let origin=format!("{scheme}://{}",host.replace(['\t','\r'],""));
    let parsed=auth::Url::parse(&origin).unwrap();
    let cb=format!("app:/cb?{query}");
    let fixture=format!("http://127.0.0.1:{}{}",pick(&["","x","+"]),i%65538);
    capture!(grants::validate(&spec),grants::parse(&spec),grants::normalized_json(&spec),
        grants::admitting(&spec,(i%2==0).then_some(line.as_str()),&url),grants::redacted(&url),
        grants::launch_names(&spec).collect::<Vec<_>>(),grants::own(&line),
        auth::origin_admits(&grant,&parsed),auth::check_grants(&session,&auth_grants,None,None),
        auth::session_grant_refusal(&auth_grants),auth::callbacks(&auth_grants),auth::carrier_callback(&auth_grants,None),
        auth::Session::from_json(&raw).map(|v|v.to_json()),session.summary_with(None),
        auth::query_pairs(&query).collect::<Vec<_>>(),auth::one_code_or_error(&cb),auth::accept(&session,&cb),
        auth::loopback_callback(&fixture),auth::declared_fixture(Some(fixture),i%2==0),auth::same(&query,&cb),
        listen::unix_path(&path),listen::grant_refusal(&line),listen::grant_prefix(&line),
        Request::get("wss://example.org").protocols([&socket]).map(|q|q.protocols),
        process::summary(&binary),canvas_capture::media_type_of(&binary),canvas_capture::path_refusal(&path),
        DrawReply::from_seam(&draw),fetch_template::encode(&template),fetch_template::expand(&template,|_|Some(socket.clone())),
        fetch_template::pointer(&json,pointer),fetch_template::graphql_error(&json));
}
fn main(){
    let args:Vec<_>=std::env::args().collect();
    let block=args.get(1).map(|s|s.parse::<u64>().unwrap());
    let mut out=String::new();
    for b in block.unwrap_or(0)..block.map_or(1000,|b|b+1) {
        let mut hash=DefaultHasher::new();
        for i in b*1000..(b+1)*1000 {
            out.clear();
            round(i,&mut out,block.is_some());
            if block.is_some(){println!("{out}")} else {out.hash(&mut hash)}
        }
        if block.is_none(){println!("{:016x}",hash.finish())}
    }
}
