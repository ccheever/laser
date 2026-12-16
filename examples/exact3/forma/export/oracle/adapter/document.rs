pub(crate) fn doc_packet(f:&Folding,contexts:&[Context],ir:Value,mut trees:Map<String,Value>)->Value {
    let axes=f.design.axes.iter().map(|a|json!([a.name.value,a.values,a.under_dark])).collect::<Vec<_>>();
    let dials=f.design.dials.iter().zip(&f.dials).map(|(d,v)|json!([d.name.value,d.kind.name(),d.value.value,v,d.range])).collect::<Vec<_>>();
    let rows=contexts.iter().map(|c|{
        let modes=c.modes.iter().map(|(a,v)|(a.clone(),Value::String(v.clone()))).collect();
        (c.name.clone(),Value::Array(vec![Value::Object(modes),Value::Bool(c.dark),trees.remove(&c.name).unwrap()]))
    }).collect();
    Value::Array(vec![Value::String(f.design.name.clone()),ir,Value::Array(axes),Value::Array(dials),Value::Object(rows),Value::String(contexts[0].name.clone())])
}
