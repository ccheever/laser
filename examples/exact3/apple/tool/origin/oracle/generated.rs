// Independent randomized comparisons. Each included function is the
// original Rust body. Only its surrounding data types are projected.
mod k {
    include!("abi/group.rs");
}
mod contract {
    pub struct AuthManifest {
        pub issuer: String,
        pub authorization_endpoint: String,
        pub token_endpoint: String,
        pub client_id: String,
        pub callback: String,
        pub secret: String,
        pub scopes: Vec<String>,
    }
}
struct Span {
    line:u32, col:u32, end_col:u32
}
include!("reference.rs");

fn next(s:&mut u64)->u32{
    *s=s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    (*s>>32) as u32
}
fn main(){
    let mut seed=0x07248ae9304bu64;
    let mut auth=contract::AuthManifest{
        issuer:"issuer".into(),authorization_endpoint:"endpoint".into(),token_endpoint:"token".into(),
        client_id:String::new(),callback:"callback".into(),secret:"name".into(),scopes:vec![]
    };
    let alphabet=["","a","ab","name","\r","\n","\r\n","\0","\t","\u{7f}","\u{80}","\u{9f}","\u{a0}","\u{feff}","ë","🦀","\u{301}","\u{2028}","🌲","東京","a z","-",".","AZ","09","\u{10ffff}"];
    let mut data=Vec::new();
    let mut cuts=Vec::new();
    let mut kept=Vec::new();
    let mut buf=[0u8;1024];
    let mut refused=0;
    let mut cases=0;
    let count=std::env::args().nth(1).map(|s|s.parse().unwrap()).unwrap_or(1_000_000u32);
    let mut swift=[0u8;16384];
    let mut stream=String::new();
    let mut rng=seed;
    for i in 0..count{
        let mut word=||alphabet[next(&mut seed) as usize%alphabet.len()];
        auth.client_id.clear();
        for _ in 0..i%9 {auth.client_id+=word();}
        auth.scopes.clear();
        kept.clear();
        for _ in 0..i%4{auth.scopes.push(word().into())}
        for _ in 0..i%7{kept.push(word().into())}
        let text=&auth.client_id;
        let ids=[i%5,0,1,text.len() as u32,u32::MAX,next(&mut seed)%33];
        let mut point=||ids[next(&mut seed) as usize%ids.len()];
        let (line,col,end_col)=(point(),point(),point());
        let got=k::at_origin_range(text.as_bytes(),line,col,end_col).unwrap();
        let expected=span_byte_range(text,Span{line,col,end_col}).map_or(u64::MAX,|(a,b)|a as u64|((b as u64)<<32));
        assert_eq!(got,expected,"case {i} {text:?} {line} {col} {end_col}");
        let valid=!invalid_id(text);
        assert_eq!(k::at_origin_entitle(0,text.as_bytes(),true,false).unwrap(),if valid {1}else{4},"id {i} {text:?}");
        let probe=!invalid_probe(text);
        assert_eq!(k::at_origin_build(true,false,false,text.as_bytes()).unwrap(),if probe {1}else{3},"probe {i} {text:?}");
        let names=["rust","rust-native","rust-typography","rust-admission","rust-vectors-typography",
                   "rust-vectors","rust-vectors-native","rust-vectors-admission","rust-vectorsx","",text];
        let mut name=String::from(names[next(&mut rng) as usize%names.len()]);
        if i&2!=0{name+="-images"}
        if i&8!=0{name+=text}
        let mut flags=vec![];
        catalogue_flags(&mut flags,&name,i&1!=0);
        let n=k::at_origin_recipe_flags(name.as_bytes(),i&1!=0,&mut buf).unwrap();
        assert_eq!(&buf[..n as usize],flags.join("\0").as_bytes(),"flags {i}");
        let fragments=["import UIKit\n","import UIKit\r\n","extension SessionView { func presentEntries() throws {} }\n",
                       REGISTRY,"\n","\r\n","}\n","}\r\n","let exact_session_open = old\n",
                       "let exact_session_identifiers = exact_origin_view_identifiers\n","\r",text,"", "import AppKit\n"];
        stream.clear();
        for _ in 0..i%12{stream+=fragments[next(&mut rng) as usize%fragments.len()]}
        let n=k::at_origin_appkit(stream.as_bytes(),&mut swift).unwrap();
        assert_eq!(&swift[..n as usize],appkit(&stream).as_bytes(),"appkit {i}");
        let n=k::at_origin_startup(1,true,false,false,false,stream.as_bytes(),text.as_bytes(),b"",&mut swift).unwrap();
        registry(&mut stream,text);
        assert_eq!(&swift[..n as usize],stream.as_bytes(),"registry {i}");
        data.clear();
        cuts.clear();
        cuts.push(0);
        for field in [&auth.issuer,&auth.authorization_endpoint,&auth.token_endpoint,&auth.client_id,&auth.callback,&auth.secret]
            .into_iter().chain(&auth.scopes).chain(&kept) {
            data.extend_from_slice(field.as_bytes());
            cuts.push(data.len() as u32);
        }
        let cap=(next(&mut seed) as usize%257).min(buf.len());
        let actual=k::at_origin_record(&data,&cuts,auth.scopes.len() as u32,&mut buf[..cap]).unwrap();
        assert_eq!(fragmented(&auth,&kept,4+(i%9) as usize),record(&auth,&kept),"window {i}");
        match record(&auth,&kept){
            Ok(s)=>{
                let n=s.len() as i64;
                if cap<s.len(){
                    assert_eq!(actual,-n,"short record {i} {data:?} {cuts:?}");
                    assert_eq!(k::at_origin_record(&data,&cuts,auth.scopes.len() as u32,&mut buf).unwrap(),n);
                } else {assert_eq!(actual,n,"record {i} {data:?} {cuts:?}");}
                assert_eq!(&buf[..s.len()],s.as_bytes(),"record {i} {data:?} {cuts:?}");
            }
            Err(why)=>{
                refused+=1;
                assert_eq!(actual,-9223372036854775806,"record {i} {data:?} {cuts:?}");
                let n=k::at_origin_account_message(6,0,b"",b"",&mut buf).unwrap();
                assert_eq!(&buf[..n as usize],why.as_bytes());
            }
        }
        cases+=1;
    }
    println!("{{\"seed\":\"07248ae9304b\",\"cases_per_query\":{cases},\"queries\":[\"range\",\"record\",\"identifier\",\"probe\",\"catalogue_flags\",\"appkit\",\"registry\",\"fragmented_record\"],\"record_refusals\":{refused}}}");
}
