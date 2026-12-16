use serde_json::Value as Json;
use std::collections::BTreeMap;
type Declarations=BTreeMap<(Declaration,String),Place>;

fn hex(s:&[u8])->String {
    s.iter().map(|b|format!("{b:02x}")).collect()
}

fn keys(s:&[u8], emit:bool) {
    let expected=std::str::from_utf8(s).ok().and_then(parse_core_row_keys);
    if emit {
        match expected {
            Some((v,u))=>println!("keys\t{}\t{}\t{}\t{}",hex(s),u.map_or(0,|x|x as u64+1),
                v.len(),v.iter().map(|s|hex(s.as_bytes())).collect::<Vec<_>>().join(",")),
            None=>println!("keys\t{}\t0\t-2\t",hex(s))
        }
        return
    }
    let mut dst=[0;1536];
    let mut ends=[0;128];
    let mut id=[0;1];
    let n=ce_inspect_keys(s,&mut dst,&mut ends,&mut id).unwrap();
    let actual=if n == -2 {None} else {
        let mut at=0;
        let v=ends[..usize::try_from(n).unwrap()].iter().map(|&i|{
            let text=std::str::from_utf8(&dst[at..i as usize]).unwrap().to_string();
            at=i as usize;
            text
        }).collect();
        Some((v,id[0].checked_sub(1).map(|v|v as u32)))
    };
    assert_eq!(actual,expected,"address {:?}",s);
}
fn decl(s:&[u8],kind:u8,emit:bool){
    let table=std::str::from_utf8(s).map(parse_declarations).unwrap_or_default();
    let tag=[Declaration::Slot,Declaration::Resource,Declaration::Action][kind as usize];
    let value=table.get(&(tag,"x".to_string()));
    if emit {
        let (file,line,col)=value.map(|p|(hex(p.file.as_bytes()),p.line,p.col)).unwrap_or(("-".into(),0,0));
        println!("decl\t{}\t{kind}\t{file}\t{line}\t{col}",hex(s));
        return
    }
    let mut bytes=[0;1024];
    let mut r=[0;2];
    let n=ce_declared(s,kind,b"x",&mut bytes,&mut r).unwrap();
    let got=if n == -2 {None} else {
        Some(Place{file:std::str::from_utf8(&bytes[..usize::try_from(n).unwrap()]).unwrap().into(),line:r[0],col:r[1]})
    };
    assert_eq!(got.as_ref(),value,"decl {:?}",s);
}
fn main(){
    if std::env::args().nth(1).as_deref()==Some("subjects"){println!("{}",subjects::sweep());return}
    let sweep=std::env::args().nth(1).is_some();
    for s in ["","/","/0","/12/123",":",":0:",":1:",":1:1",":1:α",":2:α",":+2:α",
              ":2:u0:11:u4294967295",":2:u7:11:u4294967296",":4294967296:x",":2:u2!",
              ":1:u",":3:n:0",":4:n:-0",":5:n:NaN",":5:n:bad",":3:b:x",":2:b:",
              ":9:d123:s:🐈",":3:s:\n",":4:d:s:",":2:u3/4:5:n:1.5:3:s:z",":2:s:",":2:u0",
              ":8:d42:s:ab",":3:d7:",":2:42:1:z",":1:0:",":3:s:\"",":-1:a","::","/1:10"] {
        keys(s.as_bytes(),!sweep);
    }
    keys(&[255],!sweep);
    for outer in ["slots","resources","actions","unknown","sl\\u006fts"] {
        for entry in [r#"{"file":"p","line":2,"col":3}"#,r#"{"file":"π","line":4294967297,"col":-1}"#,
            r#"{"file":"","line":null,"col":[]}"#,r#"{"file":"p","file":true}"#,
            r#"{"file":"\uD83D\uDC08","line":0.2,"col":18446744073709551615}"#,
            r#"{"file":"x","line":123,"line":0,"col":4,"col":"x"}"#,"{}","null"] {
            let s=format!(r#"{{"{outer}":{{"x":{entry}}}}}"#);
            for k in 0..3{decl(s.as_bytes(),k,!sweep)}
        }
    }
    for s in ["","{","[]",r#"{"slots":{"x":{"file":"a"}},"slots":null}"#,
            r#"{"slots":{"x":{"file":"a"},"\u0078":{}}}"#,r#"{"slots":{"x":{"file":"a"}}}x"#]{
        decl(s.as_bytes(),0,!sweep)
    }
    if !sweep{events();return}
    let mut x=0x9d37f4a8u32;
    let mut count=0u32;
    for i in 0..1_000_000 {
        x=x.wrapping_mul(1664525).wrapping_add(1013904223);
        let tag=["n:","s:","u","b:","d123:n:","d0:s:","","d:x:"][(x%8) as usize];
        let payload=match (x/8)%8 {
            0=>"π🐈".into(),1=>format!("{x}e-{}",x%330),2=>"\n\t\"".into(),3=>String::new(),
            4=>format!("{}",x as u64*10),_=>x.to_string()
        };
        let mut address=format!("/{i}:2:u0:{}:{tag}{payload}:2:u1",tag.len()+payload.len()).into_bytes();
        let kind=((x>>12)%3) as u8;
        let group=["slots","resources","actions"][kind as usize];
        let mut json=format!(r#"{{"{group}":{{"x":{{"file":"π\n{x}","line":{x},"col":{i}}}}},"ignored":[{}]}}"#,
            ["","null","[{}]","true, false"][(x>>15) as usize%4]).into_bytes();
        if x&0x10000!=0 {
            let p=(x>>20) as usize%address.len();
            address[p]=i as u8;
            let q=(x>>19) as usize%json.len();
            json[q]=(i/2) as u8;
        }
        keys(&address,false);
        decl(&json,kind,false);
        let start=(x as usize)%(json.len()+2);
        let expected=std::str::from_utf8(&json).ok().and_then(|s|s.get(..start)).map(|s|{
            let line=s.matches('\n').count() as u64+1;
            let col=s.len()-s.rfind('\n').map_or(0,|p|p+1)+1;
            (line<<32)|col as u64
        }).unwrap_or(0);
        assert_eq!(ce_source_place(&json,start as u32).unwrap(),expected,"start {start} {:?}",json);
        let prefix=[".","/","./","/a/","a/../","dir/./s","α//"][(x%7) as usize];
        let path=format!("{prefix}/a/./{x}/file");
        let directory=["","/","./","/a","a/..","dir/s","α"][(x%7) as usize];
        let expected=std::path::Path::new(&path).strip_prefix(directory)
            .map(|p|p.to_str().unwrap()).unwrap_or(&path);
        let pos=ce_inspect_relative(directory.as_bytes(),path.as_bytes()).unwrap();
        assert_eq!(&path[pos as usize..],expected,"relative {path} {directory}");
        let other=path.replace("//","/").replace("/./","/");
        let at=ce_inspect_intern(other.as_bytes(),&[other.len() as u32],path.as_bytes()).unwrap();
        assert_eq!(at,(std::path::Path::new(&path)!=std::path::Path::new(&other)) as i64,"intern {path}");
        count+=1;
    }
    println!("{count}")
}
