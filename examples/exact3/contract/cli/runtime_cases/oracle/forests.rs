// Compare K's iterative walk to the original root/child visitation rule.
mod preorder { include!("abi/preorder.rs"); }

fn verify(nodes: &[Vec<u32>], roots: &[u32], case: usize, cut: bool) -> bool {
    let mut expected = Vec::new();
    let mut todo: Vec<_> = roots.iter().rev().copied().collect();
    while let Some(i) = todo.pop() {
        let Some(row) = nodes.get(i as usize) else { continue };
        expected.push(i);
        todo.extend(row.iter().rev().copied());
    }
    let mut links = Vec::new();
    let mut edges = Vec::new();
    for row in nodes {
        links.extend([u32::try_from(edges.len()).unwrap(), u32::try_from(row.len()).unwrap()]);
        edges.extend(row);
    }
    let short = cut && !expected.is_empty();
    let mut order = vec![0; expected.len()-usize::from(short)];
    let got = preorder::cli_runtime_preorder(&links, &edges, roots, &mut order).unwrap();
    let want = if short { -1 } else { i64::try_from(expected.len()).unwrap() };
    assert!(got == want && (short || order == expected),
            "case {case} nodes {nodes:?} roots {roots:?} got {got} {order:?}, want {want} {expected:?}");
    short
}

fn main() {
    let mut seed=0x24129a17u32;
    let mut next=|| {
        seed^=seed<<13;
        seed^=seed>>17;
        seed^=seed<<5;
        seed
    };
    let mut counts=[0usize;2];
    for case in 0..1_000_000 {
        let mut rows=vec![Vec::new(); (next()%24) as usize];
        let mut roots=Vec::new();
        for i in 0..u32::try_from(rows.len()).unwrap() {
            let parent=next()%(i+1);
            let out=if parent==i { &mut roots } else { &mut rows[parent as usize] };
            if next()%7==0 { out.push(u32::MAX); }
            out.push(i);
        }
        let short=verify(&rows,&roots,case,next()%5==0);
        counts[usize::from(short)]+=1;
    }
    let depth=100_000u32;
    let mut chain:Vec<_>=(1..depth).map(|i| vec![i]).collect();
    chain.push(vec![]);
    verify(&chain,&[0],1_000_000,false);
    verify(&vec![vec![];depth as usize],&(0..depth).collect::<Vec<_>>(),1_000_001,false);
    println!("{} {} {}", counts[0], counts[1], depth);
}
