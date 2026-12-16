// Project the current plan into facts' type, field and name tables.
// Mode 4 owns the first reachable maximum and the diagnostic bytes.
fn without_carrier(plan:&exact_plan::Plan,ty:TypesId,path:&str,reason:&str)->String {
    let mut types=Vec::new();
    let mut fields=Vec::new();
    let mut names=Vec::new();
    for (i,row) in plan.types.iter().enumerate() {
        let kind=match row.kind {
            TypeKind::List=>1,
            TypeKind::Option=>2,
            TypeKind::Record=>3,
            _=>0,
        };
        types.extend([kind,row.elem.map_or(u32::MAX,|t|t.0),fields.len() as u32/3,row.fields.len,
            plan.list_maximum(TypesId(i as u32)).map_or(0,|n|n.get())]);
        for id in row.fields.iter() {
            let field=plan.field(id);
            let name=plan.str(field.name);
            fields.extend([field.ty.0,names.len() as u32,name.len() as u32]);
            names.extend_from_slice(name.as_bytes());
        }
    }
    let mut demand=[0];
    let mut dst=vec![0;(reason.len()+path.len()+128).min(u32::MAX as usize)];
    loop {
        let n=k::web_list_maximum(4,ty.0,&types,&fields,&names,reason.as_bytes(),path.as_bytes(),
            &mut demand,&mut dst).unwrap();
        if n>=0 {
            dst.truncate(n as usize);
            return String::from_utf8(dst).unwrap()
        }
        assert_eq!(n,-1);
        assert!(dst.len()<u32::MAX as usize,"K output exceeds a single ABI slice");
        dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize),0);
    }
}
