#![allow(dead_code,unused_imports)]
use std::{io::{BufRead,BufReader,Cursor},collections::{HashMap,VecDeque,BTreeMap}};
use exact_forma::Op;
use sha2::{Digest,Sha256};
use serde_json::{Value,json};
mod fs_ffi { include!("abi/server.rs"); }
mod fs_history { include!("history_abi/history.rs"); }
include!("reference.rs");
include!("original.rs");
include!("packet.rs");
include!("history.rs");
include!("history_reference.rs");
mod adapted {
    use std::io::BufRead;
    include!("line.rs");
    pub fn read(c:&mut impl BufRead,limit:usize)->Option<Option<Vec<u8>>> {
        read_line(c,limit).unwrap()
    }
}

fn route(s:&[u8])->u32 {
    let Ok(line)=std::str::from_utf8(s) else {return 14};
    if line.trim().is_empty() {return 15}
    let Ok(v)=serde_json::from_str::<Value>(line) else {return 16};
    if !v.is_object(){return 17}
    let m=v["method"].as_str();
    if m==Some("import-plan") && !marks_only(&v){return 0}
    METHODS.iter().position(|n|Some(*n)==m).map_or(0,|i|i as u32+1)
}
const METHODS:[&str;13]=["hello","describe","resolve","explain","uses","propose","scrub-fold","transaction","undo","compare","revert-plan","import-plan","export"];
fn sample(i:usize,r:usize)->Vec<u8>{
    let m=METHODS[r%METHODS.len()];
    let n=r%257;
    match i%24 {
        0=>vec![(i/24) as u8],
        1=>vec![b'"',(i/24) as u8,b'"'],
        2=>vec![b'{',b'"',255,b'"',b':',b'0',b'}'],
        3=>b" \r\n\t".to_vec(),
        4=>format!("{{\"method\":\"{m}\",\"method\":null}}").into_bytes(),
        5=>format!("{{\"method\":\"{m}\",\"method\":\"hello\"}}").into_bytes(),
        6=>format!("{{\"a\":[{{\"method\":\"{m}\"}}],\"method\":\"uses\"}}").into_bytes(),
        7=>format!("{{\"method\":\"{m}\",\"lines\":\"\\n\\t\\r\\u2603\"}}").into_bytes(),
        8=>format!("{{\"m\\u0065thod\":\"{m}\",\"marks\":[]}}").into_bytes(),
        9=>format!("{{\"method\":\"{m}\",\"value\":{r}}}").into_bytes(),
        10=>format!("{{\"method\":\"{}\"}}","x".repeat(n)).into_bytes(),
        11=>format!("{{\"method\":\"{m}\"}}[]").into_bytes(),
        12=>format!("{}0{}","[".repeat(n)," ]".repeat(n)).into_bytes(),
        13=>format!("{{\"method\":\"{m}\",\"key\":\"\n\"}}").into_bytes(),
        14=>format!("{{\"method\":\"{m}\",\"source\":null,\"marks\":[],\"sources\":[]}}").into_bytes(),
        15=>format!("{{\"method\":\"{m}\",\"marks\":[],\"baseline\":null}}").into_bytes(),
        16=>format!("{{\"method\":\"{m}\",\"marks\":[],\"source\":\"\"}}").into_bytes(),
        17=>format!("{{\"method\":\"{m}\",\"x\":-0.0}}\r\n").into_bytes(),
        18=>format!("{{\"method\":\"{m}\",\"deep\":[{{\"\\u0061\":false}},true,1.5e-10]}}").into_bytes(),
        19=>format!("{{\"method\":\"{m}\",\"x\":").into_bytes(),
        20=>b"\"\\uD800\"".to_vec(),
        21=>format!("{{\"method\":\"{m}\",\"marks\":[],\"sources\":null}}").into_bytes(),
        22=>format!("{{\"method\":\"{m}\",\"marks\":[],\"marks\":false}}").into_bytes(),
        _=>format!("{{\"method\":\"{m}\"}}").into_bytes(),
    }
}

fn frames(i:usize,s:&[u8],limit:usize,width:usize) {
    let mut a=BufReader::with_capacity(width,Cursor::new(s));
    let mut b=BufReader::with_capacity(width,Cursor::new(s));
    let rust=read_line(&mut a,limit).unwrap();
    let k=adapted::read(&mut b,limit);
    assert!(rust==k && a.get_ref().position() as usize-a.buffer().len()==b.get_ref().position() as usize-b.buffer().len(),
        "frame #{i}, limit {limit}, width {width}, input {s:?}");
}

fn compare_journal(i:usize,r:usize) {
    let field=format!("p{r}\n\u{0}\"\\\r☃");
    let one=vec![field.as_str(),"abc","app.forma","forma-1-2.tmp"];
    let fields=one.repeat(r%4);
    let json=json!({"renames":fields.chunks_exact(4).map(|f|json!({
            "tmp":f[3],"file":f[2],"digest":f[1],"before":f[0]
        })).collect::<Vec<_>>()}).to_string();
    let raw=packet(0,0,&fields);
    let mut dst=vec![0;json.len()];
    assert_eq!(fs_ffi::cli_fs_journal(&raw,&mut dst).unwrap(),json.len() as i64,"journal #{i}: {fields:?}");
    assert_eq!(dst,json.as_bytes(),"journal #{i}: {fields:?}");
}

fn compare_stale(i:usize,r:usize) {
    let snap=vec![("b".to_owned(),"","B".to_owned()),("a".to_owned(),"","A".to_owned())];
    let mut ops=vec![];
    let mut seen=BTreeMap::new();
    let mut requires=BTreeMap::new();
    let write=r&1==0;
    for (j,(p,d)) in [("a","A"),("b","B"),("c","C")].into_iter().enumerate() {
        let bits=r>>(1+5*j);
        if bits&1!=0 {ops.push((p.to_owned(),()));}
        if bits&2!=0 {seen.insert(p.to_owned(),if bits&4!=0 {d}else{"x"}.to_owned());}
        if bits&8!=0 {requires.insert(p.to_owned(),if bits&16!=0 {d}else{"y"}.to_owned());}
    }
    let contract_ops:Vec<(String,())>=vec![];
    let stale:Vec<&String>=include!("stale_expr.rs");
    let mut fields=snap.iter().flat_map(|(f,_,d)|[f.as_str(),d.as_str()]).collect::<Vec<_>>();
    fields.extend(ops.iter().map(|(p,_)|p.as_str()));
    fields.extend(seen.iter().chain(requires.iter()).flat_map(|(f,d)|[f.as_str(),d.as_str()]));
    let raw=packet(snap.len(),ops.len(),&fields);
    let mut rows=[0;5];
    let n=fs_ffi::cli_fs_stale(&raw,seen.len() as u32,write,&mut rows).unwrap();
    assert_eq!(n,stale.len() as i64,"stale #{i}: {fields:?}");
    for (k,file) in stale.iter().enumerate(){
        assert_eq!(fields[rows[k] as usize],file.as_str(),"stale #{i}: {fields:?}");
    }
}

fn main(){
    let n:usize=std::env::args().nth(1).unwrap().parse().unwrap();
    let mut seed=0x17355aa0u64;
    let name="345-000abc".to_owned();
    let mut history=history(name.clone());
    let mut model=Reference { issued:HashMap::new(), order:VecDeque::new(), session:name, next:0, client:None };
    let mut fixture=Reference { issued:HashMap::new(), order:VecDeque::new(), session:"42-a".into(), next:0, client:None };
    for j in 1..=12 {
        let id=fixture.issue(&Planned{files:vec![]},Vec::new());
        println!("{j} {id}");
    }
    let mut done=0u64;
    for i in 0..n {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let r=(seed>>32) as usize;
        let s=sample(i,r);
        let want=route(&s);
        assert_eq!(fs_ffi::cli_fs_route(&s).unwrap(),want,"route #{i}: {s:?}");
        let mut hash=[0;64];
        assert_eq!(fs_ffi::cli_digest(&s,&mut hash).unwrap(),64,"digest #{i}: {s:?}");
        assert_eq!(hash.as_slice(),digest(&s).as_bytes(),"digest #{i}: {s:?}");
        frames(i,&s,[0,1,4,s.len(),s.len().saturating_sub(1),1<<20][i%6],1+r%129);
        compare_journal(i,r);
        compare_stale(i,r);
        let text=format!("{r}\r☃");
        let path=format!("file-{}.forma",r%17);
        let planned=Planned{files:vec![(path.clone(),text.clone(),vec![Op::Restore {
            line:r as u32,remove:!r as u32,newline:r&1==0,lines:vec![text.clone(),"".into()]
        }])]};
        if i%17==0 {
            model.next+=1;
            assert_eq!(name_of(&mut history,0),format!("forma-{}-{}.tmp",model.session,model.next));
        }
        let after=vec![(path,format!("d{r}"))];
        let id=hold(&mut history,&after,&planned.files);
        let expected=model.issue(&planned,after);
        assert_eq!(id,expected,"issue #{i}: {r}");
        let query=match i%8 {
            0=>format!("inv-{}-{}",model.session,model.next.saturating_sub(r as u64%512)),
            1=>format!("inv-{}-0{}",model.session,model.next),
            2=>format!("inv-{}-{}{}",model.session,model.next,'x'),
            3=>format!("inv-x-{}",model.next),
            _=>id.clone(),
        };
        let k=borrow_inverse(&mut history,&query);
        let rust=model.issued.get(&query);
        assert_eq!(k.as_ref().map(|x|(&x.after,&x.ops)),rust.map(|x|(&x.after,&x.ops)),"select #{i}: {query}");
        if r%7==0 {
            consume_inverse(&mut history,&query);
            model.issued.remove(&query);
            model.order.retain(|s|*s!=query);
        }
        if i%5==2 {
            let c=if r%3==0 {String::new()} else {text.clone()};
            model.client=Some(c.clone());
            assert_eq!(history.writer(0,0,c.as_bytes(),&mut []).unwrap(),0);
        }
        let req=if i%3==1 {json!({"client":text})} else {json!({})};
        let expected=model.writer(&req);
        let client=optional(&req,"client").unwrap();
        let mut dst=[0u8;64];
        let count=history.writer(0,if client.is_some(){2}else{1},client.as_deref().unwrap_or("").as_bytes(),&mut dst).unwrap();
        assert_eq!(expected.as_deref().ok(),(count>=0).then(||std::str::from_utf8(&dst[..count as usize]).unwrap()),"client #{i}: {req}");
        done+=1;
    }
    for n in [(1<<20)-1,1<<20,(1<<20)+1] {
        frames(n,&vec![b'x';n],1<<20,8192);
    }
    for entry in ["cli_fs_route","cli_digest","cli_forma_serve_run","cli_fs_journal","cli_fs_stale","history.select","history.writer","history.issue"] {
        println!("{entry} {done}");
    }
}
