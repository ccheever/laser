fn projection(p: &Plan, ids: &mut BTreeMap<String, u32>) -> (Vec<u32>, Vec<u32>) {
    let mut types = Vec::new();
    let mut fields = Vec::new();
    for ty in p.types.iter() {
        types.extend([ty.kind as u32, ty.elem.map_or(u32::MAX, |v| v.0), ty.fields.start, ty.fields.len]);
    }
    for f in p.fields.iter() {
        let next = u32::try_from(ids.len()).unwrap();
        fields.extend([*ids.entry(p.str(f.name).to_owned()).or_insert(next), f.ty.0]);
    }
    (types, fields)
}

pub fn types_compatible(old_plan: &Plan, old_ty: TypesId, new_plan: &Plan, new_ty: TypesId) -> bool {
    let mut ids = BTreeMap::new();
    let (a,b) = projection(old_plan, &mut ids);
    let (c,d) = projection(new_plan, &mut ids);
    ffi::cp_data_types_compatible(&a,&b,&c,&d,old_ty.0,new_ty.0).unwrap()
}

pub(super) fn filter_open_modals(plan: &Plan, carried: &[String]) -> Vec<String> {
    let mut ids = BTreeMap::<String, u32>::new();
    let mut intern = |s: &str| {
        let next = u32::try_from(ids.len()).unwrap();
        *ids.entry(s.to_owned()).or_insert(next)
    };
    let input: Vec<_> = carried.iter().map(|s| intern(s)).collect();
    let mut events = Vec::new();
    for node in plan.nodes.iter() {
        for i in node.bindings.iter() {
            let b = plan.binding(i);
            if b.kind != BindingKind::Prop { continue; }
            if b.id == PropId::SemanticTag as u16 {
                if crate::literal_value(plan, &b).as_ref().and_then(Value::as_str) == Some("dialog") {
                    events.extend([1,0]);
                }
            } else if b.id == PropId::Id as u16 {
                match crate::literal_value(plan, &b).as_ref().and_then(Value::as_str) {
                    Some(s) => events.extend([2,intern(s)]),
                    None => events.extend([3,0]),
                }
            }
        }
        events.extend([0,0]);
    }
    let mut keep = vec![0; input.len()];
    assert_eq!(ffi::cp_data_modals(&events,&input,&mut keep).unwrap(),0);
    carried.iter().zip(keep).filter_map(|(s,k)| (k!=0).then(|| s.clone())).collect()
}
