// Compare K's normalized occurrence stream with BTreeSet order and the
// original Rust adapter's (position, name, flags) ordering. A short
// command-line count is for local iteration only.
include!(env!("BINDINGS"));
use std::collections::BTreeSet;

fn main() {
    let cases:usize=std::env::args().nth(1).unwrap().parse().unwrap();
    let pool=["z","x","a","π","🤔","$c","regionLibrary","$v","$l","$C","a0","β",""];
    let mut seed=0x6712d3f1u32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223); (seed>>8) as usize};
    let mut counts=[0;6];
    for case in 0..cases {
        let mut text=String::from("0123456789abcdef");
        let mut raw=Vec::new();
        let mut input=Vec::new();
        let mut set=BTreeSet::new();
        let mut free=true;
        for _ in 0..next()%17 {
            let name=pool[next()%pool.len()];
            let pos=(next()%17) as u32;
            let role=(next()%21) as u32;
            if matches!(role,16|17) && ["$c","regionLibrary","$v","$l"].contains(&name) {free=false}
            raw.extend([text.len() as u32,name.len() as u32,role,pos]);
            text.push_str(name);
            input.push((name,role,pos));
            set.insert(name);
        }
        let keys=set.into_iter().collect::<Vec<_>>();
        let mut want=[vec![],vec![],vec![],vec![]];
        let mut uses=vec![];
        for (name,role,at) in input {
            let id=keys.binary_search(&name).unwrap() as u32;
            if role<=16 {uses.push((at,id,role))}
            match role {
                16|17=>want[0].push(id),
                18=>want[1].push(id),
                19=>want[2].push(id),
                20=>want[3].push(id),
                _=>{}
            }
        }
        uses.sort_unstable();
        let mut rows=[0,4,0,0,0,99,99, 4,9,0,0,0,99,99, 11,16,0,0,0,99,99];
        let mut expected=rows;
        let mut values=vec![];
        for s in expected.chunks_exact_mut(7) {
            s[5]=values.len() as u32/3;
            for &(at,id,role) in &uses {
                if (s[0]..s[1]).contains(&at) {values.extend([at,id,role])}
            }
            s[6]=values.len() as u32/3;
        }
        let mut order=[0;16];
        let mut names=[0;32];
        let mut refs=[0;48];
        let mut decl=[0;16];
        let mut symbols=[0;16];
        let mut extra=[0;16];
        let mut dispatch=[0;64];
        let mut n=raw.len()/4;
        let scope=ffi::web_split_scope(text.as_bytes(),&raw).unwrap();
        assert_eq!(scope,free as i64,"scope {case}");
        let (class,answer)=match case%13 {
            0 if n>0=>{n-=1;(2,-1)},
            1 if n>0=>{raw[0]=u32::MAX;(3,-2)},
            2=>{raw.push(1);(4,-3)},
            3=>{rows[7]=3;(5,-3)},
            _=>(usize::from(!free),keys.len() as i64+1),
        };
        let got=ffi::web_split_bindings(text.as_bytes(),&raw,&mut order[..n],&mut names,&mut rows,&mut refs,
            &mut decl,&mut symbols,&mut extra,&mut dispatch).unwrap();
        assert_eq!(got,answer,"binding {case} {raw:?}");
        counts[class]+=1;
        if got<1 {continue}
        let actual=names[..keys.len()*2].chunks_exact(2)
            .map(|r|&text[r[0] as usize..(r[0]+r[1]) as usize]).collect::<Vec<_>>();
        assert_eq!(actual,keys,"keys {case}");
        assert_eq!(&symbols[..want[0].len()],want[0]);
        assert_eq!(&decl[..want[1].len()],want[1]);
        assert_eq!(&extra[..want[2].len()],want[2]);
        for (i,id) in want[3].iter().enumerate() {assert_eq!(dispatch[4*i+2],*id)}
        assert_eq!(rows,expected,"ranges {case}");
        assert_eq!(&refs[..values.len()],values,"references {case}");
    }
    println!("{counts:?}");
}
