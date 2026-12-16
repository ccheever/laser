// The original private fixture parser only uses these fields. In the
// linked check the oracle instead uses the crate's actual loader types.
#[cfg(not(linked))]
mod exact_loader {
    pub mod faults {
        pub enum Action { Answer(crate::Reply) }
        pub struct Row {
            pub prefix:String, pub method:Option<String>,pub action:Action,
            pub after:u64,pub park:bool,pub times:Option<u32>,
        }
    }
}
#[cfg(not(linked))]
pub enum Reply { Response{status:u16,headers:Vec<(String,String)>,body:Vec<u8>} }
#[cfg(linked)]
use exact_engine_api::Reply;
use exact_loader::faults::Action;
include!("parse.rs");
mod json_k { include!("fixture_abi/fixture.rs"); }
mod input_k { include!("abi/inputs.rs"); }

type Output=Result<Vec<Vec<u8>>,i64>;
fn oracle(s:&[u8])->Output{
    let text=std::str::from_utf8(s).map_err(|_|-2i64)?;
    let rows=parse_fixture_rows(text).map_err(|e|match e.as_str(){
        "fixture needs prefix"=>-3i64,"fixture needs method"=>-4,"fixture needs body"=>-5,_=>-2
    })?;
    let mut fields=Vec::new();
    for row in rows {
        fields.push(row.prefix.into_bytes());
        fields.push(row.method.unwrap().into_bytes());
        assert!(row.after==0 && !row.park && row.times.is_none());
        #[allow(irrefutable_let_patterns)]
        let Action::Answer(Reply::Response{status:200,headers,body})=row.action else {panic!()};
        assert!(headers.is_empty());
        fields.push(body);
    }
    Ok(fields)
}
fn candidate(s:&[u8])->Output{
    let mut rows=vec![0u32;s.len()+6];
    let mut data=vec![0u8;s.len()];
    let count=json_k::ffi::ai_fixture(s,&mut rows,&mut data).unwrap();
    if count<0{return Err(count)}
    Ok(rows[..usize::try_from(count).unwrap()*6].chunks_exact(2).map(|pair|{
        let start=usize::try_from(pair[0]).unwrap();
        data[start..start+usize::try_from(pair[1]).unwrap()].to_vec()
    }).collect())
}
fn fixed()->Vec<Vec<u8>>{
    [r#"[]"#,r#"[{}]"#,r#"null"#,r#"[true]"#,r#"[{"prefix":""}]"#,
     r#"[{"prefix":"a","method":""}]"#,r#"[{"prefix":"a","method":"GET","body":"ß"}]"#,
     r#"[{"prefix":true,"\u0070refix":"a","method":"GET","body":"\ud83c\udf0d"}]"#,
     r#"[{"prefix":"b","method":"POST","body":"a","body":null}]"#,
     r#"[{"prefix":"/","method":"GET","ignored":[{"method":1}],"body":"42"},{"method":"","prefix":"🚎","body":"\u0000"}]"#,
     r#"[{"prefix":"a","method":"b","body":"\ud800"}]"#,r#"[1,]"#,r#"["#,
     r#"[{"prefix":["nested"],"method":"GET","body":"ok"}]"#,
     r#"[{"prefix":"","method":"x","body":"ok"}]x"#,
     r#"[{"prefix":"","method":"x","body":"ok","extra":1e999}]"#
     ].iter().map(|s|s.as_bytes().to_vec()).chain([vec![0xff]]).collect()
}

fn next(x:&mut u32)->usize{
    *x=x.wrapping_mul(1664525).wrapping_add(1013904223);
    (*x>>8) as usize
}
fn document(seed:&mut u32,i:usize)->Vec<u8>{
    let atoms=[r#""""#,r#""é""#,r#""\u0000""#,r#""\uD83D\uDE01""#,r#""\\\"""#,
        r#""\uD800""#,"0","null","[]","{}",r#"{"body":"no"}"#,"[[]]","false","1e999"];
    let mut item=|n|atoms[next(seed)%n];
    let mut doc=format!("[{{\"prefix\":{},\"method\":{},\"body\":{},\"other\":{}}}]",
        item(6),item(6),item(6),item(atoms.len())).into_bytes();
    match i%9{
        0=>{let j=next(seed)%doc.len();doc[j]=(i/9) as u8},
        1=>doc.truncate(next(seed)%doc.len()),
        2=>{doc.pop();doc.pop();doc.extend_from_slice(format!(",\"\\u0070refix\":{}}}]",atoms[next(seed)%atoms.len()]).as_bytes())}
        3=>{let j=next(seed)%doc.len(); doc.insert(j,(next(seed)%32) as u8)}
        4=>{doc.pop();doc.extend_from_slice(format!(",{}]",atoms[next(seed)%atoms.len()]).as_bytes())}
        5=>{doc.pop();doc.pop();let n=next(seed)%132;doc.extend_from_slice(format!(",\"deep\":{}0{}}}]", "[".repeat(n),"]".repeat(n)).as_bytes())}
        6=>{let j=next(seed)%doc.len();doc[j]=b'\n'}
        7=>{let j=next(seed)%doc.len();doc[j]=(next(seed)&255) as u8}
        _=>{}
    }
    doc
}
include!("debug.rs");
fn main(){
    if std::env::args().nth(1).as_deref()==Some("debug"){return debug_cases()}
    use input_k::ffi::{ai_signal,ai_queue_size,LaserError::OverflowTrap};
    assert_eq!(ai_queue_size(true,u64::MAX,1),Ok(u64::MAX));
    assert_eq!(ai_queue_size(false,u64::MAX-1,1),Ok(u64::MAX));
    assert_eq!(ai_queue_size(false,u64::MAX,1),Err(OverflowTrap));
    assert_eq!(ai_signal(u64::MAX,false),Ok(u64::MAX));
    assert_eq!(ai_signal(u64::MAX,true),Err(OverflowTrap));
    let mut seed=0xcd4219;
    let mut total=0;
    let mut accepted=0;
    let n=std::env::args().nth(1).unwrap().parse().unwrap();
    for (i,s) in fixed().into_iter().chain((0..n).map(|i|document(&mut seed,i))).enumerate() {
        let expected=oracle(&s);
        assert_eq!(candidate(&s),expected,"case {i}: {s:?}");
        total+=1;
        accepted+=usize::from(expected.is_ok());
        if n==0 {
            print!("{} ",hex(&s));
            match expected{
                Err(code)=>println!("{code}"),
                Ok(fields)=>{print!("{}",fields.len()/3);for field in fields{print!(" {}",hex(&field))}println!()}
            }
        }
    }
    let mut seed=0x045ef373;
    let mut words=vec![0u32;128];
    let mut url_seed=0x89ce41;
    for i in 0..n{
        let mut url=[b"exact3://".as_slice(),b"HTTP://",b"https:",b"x:",b"/a:",b":",b"//",b""]
            [next(&mut url_seed)%8].to_vec();
        let parts:[&[u8];16]=[b"",b"/",b"?",b"#",b" a ",b"%20",b"\t",b"/../",b"/.",b"@",
                                b"x:y",b"&","é".as_bytes(),b"\n",b"a",b"=1"];
        for _ in 0..next(&mut url_seed)%10{url.extend_from_slice(parts[next(&mut url_seed)%16]);}
        if i%4==0{url.push((i/4) as u8)}
        let expected=std::str::from_utf8(&url).ok().map(|s|exact_apple_session::strip_app_scheme(if s.is_empty(){"/"}else{s}));
        let got=loop {
            let offset=json_k::ai_location(&mut words,&url).unwrap();
            if offset<0 {break None}
            if offset==0 {words.resize(words.len()*2,0);continue}
            let p=usize::try_from(offset).unwrap();
            break Some(words[p+1..][..usize::try_from(words[p]).unwrap()].iter().map(|&b|u8::try_from(b).unwrap()).collect::<Vec<_>>())
        };
        assert_eq!(got.as_deref(),expected.as_ref().map(|s|s.as_bytes()),"url {i}: {url:?}");
        let mut s=[0u8;32];
        for b in &mut s{*b=next(&mut seed) as u8;}
        let (a,b)=(next(&mut seed)%34,next(&mut seed)%34);
        let mut bytes=&s[..];
        if i%2==0 {bytes="a🚌é0😶\0xy".as_bytes()}
        let image=bytes.get(a..).and_then(|t|t.get(..b)).is_some_and(|s|std::str::from_utf8(s).is_ok());
        let field=match std::str::from_utf8(bytes){
            Err(_)=>-3,Ok(text)=>text.get(a..).map_or(-4,|v|v.len() as i64)
        };
        assert_eq!(input_k::ffi::ai_field(0,0,true,bytes,u32::try_from(a).unwrap()).unwrap(),field,"{bytes:?} {a}");
        assert_eq!(input_k::ffi::ai_image(bytes,u32::try_from(a).unwrap(),u32::try_from(b).unwrap()).unwrap(),image,"{bytes:?} {a} {b}");
    }
    if n>0{println!("{total} {accepted} {n}")}
}
fn hex(s:&[u8])->String {
    if s.is_empty(){return "-".to_string()}
    s.iter().map(|b|format!("{b:02x}")).collect()
}
