fn words(w:&[u32])->String{
    w.iter().map(u32::to_string).collect::<Vec<_>>().join(",")
}
fn graph_cases(file:&mut std::fs::File) {
    use crate::components_frames::{prune_nested_dag,reachable_component_use_counts};
    use std::io::Write;
    let mut seed=321751u32;
    for n in [1,2,3,6,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30] {
        let mut source=String::new();
        let mut keep=BTreeSet::new();
        for i in 0..n {
            source+=&format!("component C{i}\n  view\n    column\n");
            let mut draw=|| {seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed>>8};
            if i>0 && (n<=19||draw()%3>0){keep.insert(format!("C{i}"));}
            let mut targets=vec![];
            if n<=19 {
                if i+1<n {targets.push(i+1);}
                if n==19 && i==18 {targets.push(1);}
            } else {
                for _ in 0..draw()%5 {targets.push(1+draw()%n);}
            }
            for t in targets {source+=&format!("      C{t}()\n");}
            source+="      text \"end\"\n";
        }
        let input=contract_syntax::parse(&source).unwrap();
        let (names,vertices,targets)=graph::graph(&input,&keep);
        let counts=reachable_component_use_counts(&input);
        prune_nested_dag(&input,&mut keep);
        let hits:Vec<_>=names.iter().map(|name|counts.get(name).copied().unwrap_or(0) as u32).collect();
        let kept:Vec<_>=names.iter().map(|&name|u32::from(keep.contains(name))).collect();
        for (tag,values) in [("counts",hits),("prune",kept)] {
            writeln!(file,"{tag}\t{}\t{}\t{}",words(&vertices),words(&targets),words(&values)).unwrap();
        }
    }
}
