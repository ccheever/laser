use contract_syntax::{Node,File};
use std::collections::HashSet;
mod k {include!("abi/named.rs");}
include!("names_adapter.rs");
include!("reach.rs");

fn main(){
    let mut seed=371u32;
    let sample=std::env::args().nth(1).map(|s|s.parse::<usize>().unwrap());
    let mut files=Vec::new();
    for n in 1..=9 {
        let mut s=String::new();
        for i in 0..n {
            s+=&format!("component C{i}:\n  view:\n    column:\n      text \"x\"\n");
            for j in 0..i%4 {
                s+=&format!("      C{}()\n",(i+j+1)%(n+1));
            }
        }
        files.push(contract_syntax::parse(&s).unwrap());
    }
    let limit=sample.unwrap_or(40);
    for i in 0..limit {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let file=&mut files[i%9];
        let n=file.components.len();
        let r=seed as usize%n;
        if i>8 {
            file.components[r].name=match seed%12 {
                0=>String::new(), 1=>"列車".into(), 2=>"C".into(), 3=>"C00".into(),
                _=>format!("C{}",(seed>>12)as usize%(n+1))
            };
        }
        let root=&file.components[(seed>>8)as usize%n];
        let reached=reachable(file,root);
        let want=file.components.iter().map(|c|u8::from(reached.contains(&c.name))).collect::<Vec<_>>();
        let (text,ends,tags)=snapshot_names(file,&root.name);
        if sample.is_some() {
            let mut dst=vec![9;n];
            let mut tmp=vec![0;ends.len()*3];
            assert!(k::cli_snapshot_named_components(&text,&ends,&tags,&mut tmp,&mut dst).unwrap(),"{i}: {text:?} {ends:?} {tags:?}");
            assert_eq!(dst,want,"{i}: {text:?} {ends:?} {tags:?}");
        } else {
            let hex=|s:&[u8]|s.iter().map(|x|format!("{x:02x}")).collect::<String>();
            println!("{}\t{}\t{}\t{}",hex(&text),ends.iter().map(u32::to_string).collect::<Vec<_>>().join(","),hex(&tags),hex(&want));
        }
    }
    if sample.is_some(){println!("{limit}");}
}
