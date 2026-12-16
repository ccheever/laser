use contract_syntax::{Node, File};
use std::collections::HashSet;
include!("entry_adapter.rs");
include!("reach.rs");
fn main(){
    let mut seed=371u32;
    for case in 0..48 {
        let mut source=String::new();
        let count=1+case%9;
        for i in 0..count {
            source+=&format!("component Comp{i}:\n  view:\n    column:\n      text \"{i}\"\n");
            for _ in 0..case%5 {
                seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
                source+=&format!("      Comp{}()\n",(seed>>16)%(count+1));
            }
        }
        let file=contract_syntax::parse(&source).unwrap();
        let root=&file.components[case as usize%file.components.len()];
        let (names,edges)=snapshot_graph(&file,&root.name);
        let reached=reachable(&file,root);
        let mut result=vec![0;names.len()];
        for name in reached {result[names[&name] as usize]=1;}
        println!("{}\t{}",edges.iter().map(u32::to_string).collect::<Vec<_>>().join(","),
                 result.iter().map(u8::to_string).collect::<String>());
    }
}
