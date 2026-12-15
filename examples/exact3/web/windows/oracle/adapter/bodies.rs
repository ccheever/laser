    use crate::windows_k as k;
    let mut dictionary=vec![0;plan.strings.len()];
    let mut bindings=Vec::new();
    for b in plan.bindings.iter(){
        bindings.extend([b.kind as u32 | ((b.written as u32)<<16),b.expr.offset,b.expr.len]);
    }
    let mut owners=vec![0;plan.bindings.len()];
    assert_eq!(k::web_grouped_bodies(&bindings,&mut owners).unwrap(),0);
    k::observed("bodies");
    let mut edits=Vec::with_capacity(owners.len());
    for (i,&owner) in owners.iter().enumerate() {
        let old=plan.binding(BindingsId(i as u32)).expr;
        let new=if owner==i as u32+1{specialize(plan,old,&mut dictionary)}else{Some(old)};
        let code=new.unwrap_or(old);
        edits.push(k::WebWindowsPatch{offset:code.offset,size:code.len,remove:new.is_none() as u32});
    }
    let mut ranges:Vec<_>=plan.nodes.iter().map(|n|[n.bindings.start,n.bindings.len])
        .chain(plan.looks.iter().map(|l|[l.bindings.start,l.bindings.len])).flatten().collect();
    let mut moves=vec![0;bindings.len()];
    let mut prefix=vec![0;owners.len()+1];
    let n=k::web_grouped_compact(&owners,&edits,&mut prefix,&mut moves,&mut ranges).unwrap();
    let kept=usize::try_from(n).unwrap();
    k::observed("compact");
    if kept!=owners.len() {
        let dest=plan.nodes.to_mut().iter_mut().map(|n|&mut n.bindings)
            .chain(plan.looks.iter_mut().map(|l|&mut l.bindings));
        for (range,source) in dest.zip(ranges.chunks_exact(2)){
            range.start=source[0];
            range.len=source[1];
        }
    }
    let dst=plan.bindings.to_mut();
    for (i,row) in moves.chunks_exact(3).take(kept).enumerate(){
        dst.swap(i,row[0] as usize);
        dst[i].expr=Code{offset:row[1],len:row[2]};
    }
    dst.truncate(kept);
}
