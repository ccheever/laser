use contract::{CompileError,warning_rank};
use contract_syntax::Span;
use std::collections::BTreeMap;
use serde_json::json;
include!("diff.rs");
include!("titles.rs");
include!("selection.rs");
struct Line {text:String}
struct Checked {holes:BTreeMap<(u32,u32,u32,u32),u32>}

fn diff(old:&str,new:&str,n:u32) {
    let lines:Vec<_>=(0..n).map(|_|Line{text:"use π".into()}).collect();
    let (a,b,rep)=minimal_diff_range(old,new);
    let label=if n==0 || old==new {String::new()}else{title(&lines)};
    #[cfg(not(generated))]
    println!("D\t{}",json!([old,new,n,label,a,b,a+rep.len()]));
    #[cfg(generated)] {
        let mut dst=[0;80];
        let mut span=[0;3];
        let k=cli_k::report::cli_use_edit(old.as_bytes(),new.as_bytes(),"use π".as_bytes(),n,&mut span,&mut dst).unwrap();
        assert_eq!(&dst[..k as usize],label.as_bytes());
        if k>0 {assert_eq!(span,[a as u32,b as u32,(a+rep.len())as u32]);}
    }
}

fn report(seed:u32) {
    let ids=["lower-termination-bound","lower-symbol-alias","lower-symbol-platform","type-hole","contract-use-missing","lower-header-nested","other"];
    let names=["root","x","ß","a"];
    let uses=(seed%5)as usize;
    let errors=if seed&1==0 {3} else {0};
    let warnings=7;
    let mapped=errors==0 && seed%3!=0;
    let mut buf=String::new();
    let mut rows=Vec::new();
    let mut files=BTreeMap::new();
    let mut queue=BTreeMap::<String,Vec<u32>>::new();
    let mut expected=Vec::new();
    let mut holes=Vec::new();
    let mut checked=Checked{holes:BTreeMap::new()};
    for j in 0..seed%4 {
        let source=if seed%7==0 {j+7} else {j};
        holes.extend([source,1,3,4]);
        checked.holes.insert((source,1,3,4),j);
    }
    let start=uses+1;
    let mut items=Vec::new();
    for i in 0..start+errors+warnings+3 {
        let name=names[(i*((seed as usize/5)%4+1))%4].to_owned();
        let id=ids[(i+seed as usize)%ids.len()];
        let message=if seed%3!=0 {" blank on web too"}else{"normal"};
        let s=Span::at(if seed%11==0 {2}else{1},3,4,i as u32%3);
        for part in [name.as_str(),id,message] {
            rows.extend([buf.len() as u32,part.len() as u32]);
            buf.push_str(part);
        }
        rows.extend([s.source_id,s.line,s.col,s.end_col]);
        if i<start {
            let owner=*files.entry(name.clone()).or_insert(i as u32);
            expected.extend([i as u32,0,0,0,owner,0,0,u32::MAX]);
            if i>0 {
                let list=queue.entry(name).or_default();
                if let Some(last)=list.last(){expected[*last as usize*8+7]=i as u32;}
                list.push(i as u32);
            }
        }else{
            items.push(CompileError{pass:"warning",id:id.into(),message:message.into(),span:s,file:Some(std::path::Path::new(&name).into()),related:Box::new([])});
        }
    }
    let mapped_warnings=items.split_off(errors+warnings);
    let plain=items.split_off(errors);
    let offset=|e:&CompileError| {
        let name=e.file.as_ref().unwrap().to_str().unwrap();
        (start..rows.len()/10).find(|&i|{
            let s=&rows[i*10..][..10];
            let get=|k:usize|&buf[s[k]as usize..][..s[k+1]as usize];
            get(0)==name && get(2)==e.id && s[6]==e.span.source_id
        }).unwrap() as u32
    };
    for err in items.into_iter().chain(select(plain,mapped_warnings,mapped)){
        let i=offset(&err);
        let name=err.file.as_ref().unwrap().to_str().unwrap().to_owned();
        let owner=*files.entry(name.clone()).or_insert(i);
        let (hole,fixes)=lookup(&err,&checked,&mut queue,name);
        expected.extend([i,i,i,i,owner,i,hole.unwrap_or(u32::MAX),fixes.first().copied().unwrap_or(u32::MAX)]);
    }
    #[cfg(not(generated))]
    println!("R\t{}",json!([buf,rows,holes,uses,errors,warnings,mapped,expected]));
    #[cfg(generated)] {
        let mut dst=vec![0;rows.len()/10*8];
        let n=cli_k::report::cli_report(buf.as_bytes(),&rows,&holes,uses as u32,errors as u32,warnings as u32,mapped,&mut dst).unwrap();
        assert_eq!(&dst[..n as usize*8],expected);
    }
}
#[cfg(not(generated))]
fn main(){
    for (a,b,n) in [("","a",1),("a","",2),("a","a",1),("b","c",0),("aéx","aëx",3),("π水z","π水z",14),("aϑ","aё",1),("x","xyz",1),("aβz","βz",1),("αβ","xβ",2)] {diff(a,b,n);}
    for i in 0..32 { report(i); }
}
#[cfg(generated)]
fn main(){
    let limit=std::env::args().nth(1).map(|v|v.parse().unwrap()).unwrap_or(1_000_000);
    for i in 0..limit {
        let a=char::from_u32(i%0x100000+0x10000).unwrap();
        let b=char::from_u32((i^0x1041)%0x100000+0x10000).unwrap();
        diff(&format!("{i} {a}π"),&format!("{i} {b}π"),i%13);
        report(i);
    }
    println!("report={limit} diff={limit}");
}
