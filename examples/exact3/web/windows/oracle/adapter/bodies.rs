    use crate::windows_k as k;
    let mut resolved = BTreeMap::new();
    let mut removed = Vec::new();
    let mut bindings=Vec::new();
    for b in plan.bindings.iter(){
        bindings.extend([b.kind as u32 | ((b.written as u32)<<16),b.expr.offset,b.expr.len]);
    }
    let mut owners=vec![0;plan.bindings.len()];
    assert_eq!(k::web_grouped_bodies(&bindings,&mut owners).unwrap(),0);
    k::observed("bodies");
    let mut changes=vec![None;owners.len()];
    for (index,owner) in owners.into_iter().enumerate(){
        if owner==0{continue}
        let first=owner as usize-1;
        let old=plan.binding(BindingsId(index as u32)).expr;
        if first==index {
            changes[first]=specialize(plan,old,&mut resolved);
        }
        if let Some(code)=changes[first] {
            if code!=old{plan.bindings.to_mut()[index].expr=code;}
        } else {
            removed.push(index as u32);
        }
    }
