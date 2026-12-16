// Differential model of the projected name lookup in host_commands.rs.
// Use a Rust map and set as in the pinned implementation. Projected node
// order deliberately differs from both generation order and walk order.
#[path="abi/input.rs"]
#[allow(dead_code)]
mod k;
use std::collections::{BTreeMap,BTreeSet};

fn main() {
    let labels=["", "house", "ø", "ab", "a\0", "b", "Home", "?", "🐦"];
    let mut random=0xbd26_f312u32;
    let mut next=||{
        random^=random<<13;
        random^=random>>17;
        random^=random<<5;
        random as usize
    };
    let mut names=Vec::new();
    let mut ends=Vec::new();
    let mut children=Vec::new();
    let mut roots=Vec::new();
    let mut stack=Vec::new();
    let mut count=0;
    for _ in 0..1_000_000 {
        let n=1+next()%12;
        let mut ids=[0u64;12];
        let mut live=[0u8;12];
        let mut stops=[0u32;12];
        let mut parent=[0;12];
        let mut id=["";12];
        names.clear();
        ends.clear();
        children.clear();
        roots.clear();
        for i in 0..n {
            ids[i]=((next() as u64)<<32)|(11-i) as u64;
            live[i]=(next()%3!=0) as u8;
            id[i]=labels[next()%labels.len()];
            parent[i]=next()%(i+1);
            if parent[i]==i {roots.push(ids[i]);}
            names.extend_from_slice(id[i].as_bytes());
            ends.push(names.len() as u32);
        }
        for i in 0..n {
            for j in i+1..n {
                if parent[j]==i {children.push(ids[j]);}
            }
            stops[i]=children.len() as u32;
        }
        // Unresolvable roots do not visit a recycled slot.
        roots.push(ids[0]^(1u64<<32));
        let mut map=BTreeMap::new();
        let mut ambiguous=BTreeSet::new();
        stack.extend(roots.iter().copied().rev());
        while let Some(key)=stack.pop(){
            let i=11-key as u32 as usize;
            if ids[i]!=key {continue}
            if live[i]!=0 {
                if map.contains_key(id[i]) {ambiguous.insert(id[i]);}
                else {map.insert(id[i],i as u32+1);}
            }
            for j in (i+1..n).rev() {
                if parent[j]==i {stack.push(ids[j]);}
            }
        }
        let mut pictures=[0;4];
        let mut expected=[0;4];
        let mut got=[999;4];
        for i in 0..4 {
            let query=labels[next()%labels.len()];
            names.extend_from_slice(query.as_bytes());
            ends.push(names.len() as u32);
            pictures[i]=(next()%2) as u8;
            if pictures[i]==0 || !ambiguous.contains(query){
                expected[i]=map.get(query).copied().unwrap_or_default();
            }
        }
        assert!(k::ce_input_host_project(&ids[..n],&roots,&children,&stops[..n],&live[..n],&names,&ends,&pictures,&mut got).unwrap());
        assert_eq!(got,expected);
        count+=1;
    }
    println!("{count}");
}
