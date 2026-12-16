// Isolate the complete adapters with the real plan roster and mask cell.
// A second run per exported operation returns before entering K.
extern crate self as lower_abi;
include!(env!("PROBE_BINDINGS"));
use exact_plan::Stdlib;
use std::collections::BTreeMap;
type Checked<T> = Result<T, String>;
struct Facts { expr_helpers: std::cell::Cell<helpers::Helpers> }
struct Plan { facts: Facts }
include!(env!("PROBE_PATHS"));
include!("adapter/files.rs");
include!("adapter/reasons.rs");
include!("adapter/closure.rs");
include!("adapter/facts.rs");
include!("adapter/fields.rs");
include!("adapter/publish.rs");
include!("adapter/validate.rs");
include!("adapter/analysis.rs");
include!("adapter/fold.rs");
mod lowering { pub(crate) use super::grow_slice; }

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn decode(bytes: &str) -> String {
    String::from_utf8((0..bytes.len()).step_by(2)
        .map(|i| u8::from_str_radix(&bytes[i..i+2],16).unwrap()).collect()).unwrap()
}
include!("dispatch.rs");
fn main() {
    if std::env::var_os("SKIP_LOWER").is_some() {
        std::panic::set_hook(Box::new(|_|std::process::exit(91)));
    }
    assert_eq!(grow_slice(64),128);
    assert_eq!(grow_slice(1<<30),1<<31);
    assert_eq!(grow_slice(1<<31),u32::MAX as usize);
    dispatch();
    use helpers::{Helper,Helpers};
    let plan=Plan{facts:Facts{expr_helpers:Default::default()}};
    for h in Helper::ALL {
        assert!(!h.needed(&plan));
        h.require(&plan);
        assert!(h.needed(&plan));
    }
    let mut count=0;
    for line in include_str!("vectors.txt").lines() {
        let args:Vec<_>=line.split(' ').collect();
        let num=|i:usize| args[i].parse::<usize>().unwrap();
        match args[0] {
            "call" => {
                let f=Stdlib::ALL[num(1)];
                assert_eq!(calls::check(f) as usize,num(2));
                assert_eq!(calls::can_refuse(f) as usize,num(3));
                assert_eq!(helpers::function_helper(f).map_or(17,|h|h as usize),num(4));
            }
            "source" => {
                let s=Helper::ALL.get(num(1)).map_or_else(Helper::measure_value,|h|h.source());
                assert_eq!(hex(s.as_bytes()),args[2]);
            }
            "defs" => {
                let mut value=Helpers::default();
                for h in Helper::ALL {
                    if num(1)&(1<<h as usize)!=0 {
                        value=value.union(Helpers::default().with(h));
                    }
                }
                let js=value.definitions(num(2)&1!=0,num(2)&2!=0).unwrap();
                assert_eq!(hex(js.as_bytes()),args[3]);
            }
            "concat" => {
                let (a,b)=(decode(args[1]),decode(args[2]));
                assert_eq!(hex(helpers::concat_fits(&a,&b).as_bytes()),args[3]);
                assert_eq!(hex(helpers::checked_concat(&a,&b).as_bytes()),args[4]);
            }
            "file" => {
                let n=num(1);
                let mut files=BTreeMap::new();
                if n<=3 {
                    for (k,v) in [("",vec![]),("index.html",b"hello".to_vec()),("é",vec![0,255,4])].into_iter().take(n) {
                        files.insert(k.to_string(),v);
                    }
                } else {
                    files.insert(String::new(),(0..n).map(|n|n as u8).collect());
                }
                let bytes=canonical_artifact_bytes(&files);
                assert_eq!(hex(&bytes),args[2]);
                assert_eq!(canonical_artifact_digest(&files),args[3]);
                assert_eq!(sha256_hex(&bytes),args[3]);
            }
            "reuse" => {
                let words:Vec<_>=args[3].split(',').filter(|v|!v.is_empty()).map(|v|v.parse().unwrap()).collect();
                assert_eq!(reuse(&words,num(1) as u32),num(2)!=0);
            }
            _ => continue,
        }
        count+=1;
    }
    assert_eq!(known_text(0,0,f64::INFINITY.to_bits(),0,false).as_deref(),Some("nonfinite literal"));
    assert_eq!(known_text(6,0,0,2,false),None);
    assert_eq!(known_text(6,0,0,3,false).as_deref(),Some("non-scalar or persisted active state"));
    for line in include_str!("vectors.extra").lines().filter(|x|x.starts_with("reasons ")) {
        let args:Vec<_>=line.split(' ').collect();
        let data:Vec<_>=(0..args[5].len()).step_by(2).map(|i|u8::from_str_radix(&args[5][i..i+2],16).unwrap()).collect();
        let run=|mode|reduce_codes(mode,&data,&[data.len() as u64],&[],&[],&[],&[],&[0,0,0,1],&decode(args[2]));
        assert_eq!(run(0).0,args[3].parse().unwrap());
        assert_eq!(run(2).1,decode(args[4]).as_bytes());
        count+=1;
    }
    for line in include_str!("vectors.extra").lines().filter(|x|x.starts_with("fold ")) {
        let args:Vec<_>=line.split(' ').collect();
        let num=|i:usize|args[i].parse::<u64>().unwrap();
        let tags=match num(2) {1=>[1,255,255],2=>[1,1,255],3=>[1,0,0],_=>unreachable!()};
        let (scalar,text)=fold_words(num(1) as u32,tags,&decode(args[3]),&decode(args[4]),num(5),num(6));
        assert_eq!(scalar,[num(7),num(8)]);
        assert_eq!(text,decode(args[9].strip_suffix(".").unwrap()));
        count+=1;
    }
    assert_eq!(plan_facts(&[4,40,6,0,0,0,0,40],&[0,2,2,6],&[0,0]),[1,0]);
    assert_eq!(template_slot("s0"),"String(s0)");
    assert_eq!(checked_number("s0","width",false),"((v)=>{if(!Number.isFinite(v)||v<0)throw Error('Invalid width');return v})(s0)");
    let mut mapped_rows=[0,0,0,0,0,1,0,0,0,0,1,1,0,0,0,1,2,1];
    assert_eq!(mapped(&mut mapped_rows,2,true,"abx","test",&[u32::MAX,0,u32::MAX,0,0,4]),"(x?a:b)");
    for line in include_str!("vectors.extra").lines().filter(|x|x.starts_with("field ")) {
        let args:Vec<_>=line.split(' ').collect();
        let text=decode(args[3].strip_suffix(".").unwrap());
        for prop in 0..2 {
            assert_eq!(field_matches(&[0,0,0,0,0,1],0,0,prop,&[0,text.len() as u32],&text),args[prop as usize+1]=="1");
        }
        count+=1;
    }
    let mut nodes=[0,0,0,0,0,0,0,0,0,0,0,1,0,0,1,0];
    let (count2,tape,events)=expansion(&mut nodes,&[2,3],&[u32::MAX,0,u32::MAX,0,0,1,1,1],"xx");
    assert_eq!(count2,2);
    assert_eq!(&tape[..4],&[0,1,1,0]);
    assert_eq!(events,[3,0,0,3]);
    for line in include_str!("vectors.extra").lines().filter(|x|x.starts_with("publish ")) {
        let args:Vec<_>=line.split(' ').collect();
        let mut text=b"dbadset".to_vec();
        let input=decode(args[1]);
        text.extend(input.bytes());
        let mut strings=vec![0;2*args[2].parse::<usize>().unwrap()];
        strings.extend([7,input.len() as u32]);
        let mut rows=Vec::new();
        for (i,(name,len)) in [(0,1),(1,3),(4,3)].into_iter().enumerate(){
            let bytes=args[i+3];
            rows.extend([name,len,text.len() as u32,(bytes.len()/2) as u32,(i==2) as u32]);
            text.extend((0..bytes.len()).step_by(2).map(|x|u8::from_str_radix(&bytes[x..x+2],16).unwrap()));
        }
        let (data,idx)=publish(args[6],"recipe",&text,&strings,&rows,2,&[2,0],false);
        assert_eq!(&idx[4..6],&[2,1]);
        let get=|i:usize|std::str::from_utf8(&data[idx[i] as usize..(idx[i]+idx[i+1]) as usize]).unwrap();
        assert_eq!([get(0),get(2),get(6),get(8),get(12),get(14)],[args[6],"recipe","derive d",args[7],"action set",args[9]]);
        for (i,j) in [(10,8),(16,10),(18,11)] {assert_eq!(get(i),decode(args[j]));}
        let bodies=[get(6),get(8),get(10),get(12),get(14),get(16)];
        review(b"page",get(0),get(2),"recipe",false,&[get(18).into()],bodies.into_iter(),
            &text,&strings,&rows,2,&[2,0],false).unwrap();
        count+=1;
    }
    for line in include_str!("vectors.extra").lines().filter(|x|x.starts_with("validation ")) {
        let args:Vec<_>=line.split(' ').collect();
        let i=args[1];
        let digest=sha256_hex(b"page");
        let bodies=["derive d","h","\"a\\b\""];
        let why=review(b"page",if i=="1" {"X"} else {&digest},if i=="2" {"Y"} else {"r"},"r",
            i!="0" && i!="4",&["a".into(),"\0\nα\u{301}".into()],
            bodies.into_iter().take(if i=="4" || i=="5" {3} else {0}),&[],&[],&[],0,&[],false);
        assert_eq!(why.err().unwrap_or_default(),decode(args[2].strip_suffix(".").unwrap()));
        count+=1;
    }
    assert!(capture(true,true,"@argument:x"));
    assert!(!capture(true,false,"@argument:x"));
    assert_eq!(constant_flags(2),7);
    assert_eq!(id_flags(6),9);
    assert!(navigation(true,0,Some(true)));
    assert!(!navigation(true,0,None));
    assert_eq!(choice_bits(0,1,2,0,true),3);
    for line in include_str!("vectors.extra").lines().filter(|x|x.starts_with("hint ")) {
        let args:Vec<_>=line.split(' ').collect();
        let dec=|s:&str|decode(s.strip_suffix(".").unwrap());
        let (a,b)=(dec(args[1]),dec(args[2]));
        let n=a.len() as u32;
        let rows=[0,0,0,n,0,0,n,b.len() as u32,1,2,0,0];
        assert_eq!(hint_delta(&rows,3,&(a+&b)),args[3].split(',').map(dec).collect::<Vec<_>>());
        count+=1
    }
    println!("{count}");
}
