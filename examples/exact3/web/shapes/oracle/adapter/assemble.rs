    let mut fields = vec![test_id];
    for i in 0..count {
        let value = literal(plan, plan.args[(first+i) as usize].expr)?;
        fields.push(value[1..].to_owned());
    }
    let mut ids = nodes.map(|i| u32::try_from(i).unwrap()).to_vec();
    ids.push(crate::bindings::runtime_id(plan, binding).try_into().unwrap());
    ids.push(slot.try_into().unwrap());
    let record = ShapeRecord {
        raw: crate::shapes_bridge::emit(68, &ids, &fields.iter().map(String::as_str).collect::<Vec<_>>()),
        #[cfg(test)]
        inspection: Default::default(),
    };
    let properties = crate::shapes_bridge::emit(70, &properties, &values.iter().map(String::as_str).collect::<Vec<_>>());
