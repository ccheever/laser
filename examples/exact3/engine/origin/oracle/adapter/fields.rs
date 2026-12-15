    let tag=|ty:TypesId| match plan.types.get(ty.0 as usize).map(|t|t.kind) {
        Some(TypeKind::Number)=>2, Some(TypeKind::Bool)=>3, Some(TypeKind::String)=>4,
        Some(TypeKind::Option)=>5, _=>0,
    };
    plan.type_(declaration.shape).fields.iter().map(|id|{
        let field=plan.field(id);
        let elem=plan.types.get(field.ty.0 as usize).and_then(|t|t.elem).map_or(0,tag);
        let result=k::eo_field_kind(tag(field.ty),elem,declaration.served.is_some()).unwrap();
        let kind=match result&7 {
            2=>TypeKind::Number, 3=>TypeKind::Bool, 4=>TypeKind::String,
            _=>return Err(format!("collection {:?}: field {:?} must be a string, number or bool in this slice",
                declaration.name,plan.str(field.name))),
        };
        Ok(RowField{kind,optional:result&8!=0})
    }).collect()
