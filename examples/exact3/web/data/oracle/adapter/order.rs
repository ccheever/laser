fn checked_answer(plan: &Plan, ty: TypesId, answer: Value) -> Result<Value, Refusal> {
    let mut types = Vec::new();
    let mut fields = Vec::new();
    let mut names = Vec::new();
    for row in &plan.types {
        match row.kind {
            TypeKind::List | TypeKind::Option => types.extend([1,row.elem.unwrap().0,0]),
            TypeKind::Record => {
                types.extend([2,fields.len() as u32/3,row.fields.len]);
                for id in row.fields.iter() {
                    let f=plan.field(id);
                    let n=plan.str(f.name);
                    fields.extend([f.ty.0,names.len() as u32,n.len() as u32]);
                    names.extend(n.as_bytes());
                }
            }
            _=>types.extend([0,0,0])
        }
    }
    let (orders,inner)=match &answer {
        Value::Record(parts)=>match parts.as_ref() {
            [Value::List(orders),value]=>(orders.as_ref(),value),
            _=>(&[][..],&answer)
        },
        _=>(&[][..],&answer)
    };
    let mut detail=[0;2];
    let bytes:Vec<u8>=orders.iter().flat_map(Value::to_bytes).collect();
    let status=k::web_data_orders(&types,&fields,&names,&bytes,ty.0,&mut detail).unwrap();
    if status==1 {
        let row=plan.type_(TypesId(detail[0]));
        let expected:Vec<_>=row.fields.iter().map(|id|plan.str(plan.field(id).name)).collect();
        let actual=match orders.get(detail[1] as usize) {
            Some(Value::List(v))=>v.iter().map(Value::as_str).collect::<Option<Vec<_>>>(),
            _=>None
        }.map_or_else(||"no field names".into(),|v|format!("{v:?}"));
        return Err(Refusal::new("web.rust-bake-type",format!("Shape {} declares {expected:?}. Rust answers with {actual}. Match the Rust field order to the shape",plan.str(row.name))))
    }
    if status==2 {
        let mut root=plan.type_(ty);
        while root.kind!=TypeKind::Record {root=plan.type_(root.elem.unwrap())}
        return Err(Refusal::new("web.rust-bake-type",format!("Shape {} has extra Rust field orders. Supply one order per record in the shape",plan.str(root.name))))
    }
    assert_eq!(status,0);
    let value=if detail[1]>0 {inner.clone()} else {answer};
