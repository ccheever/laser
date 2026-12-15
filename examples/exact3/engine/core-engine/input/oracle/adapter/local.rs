#[cfg(exact_native)]
fn ce_local_drop(props:&exact_core::scene_delta::Properties,wire:&str,event:exact_plan::EventKind) -> Option<Value> {
    use exact_core::scene_delta::columns::Value as Column;
    use exact_schema::PropId;
    use exact_plan::EventKind;
    let mut pool=vec![0u8,0];
    let mut column=|key:PropId| match props.carried().as_ref().and_then(|c|c.get(key as u16)) {
        Some(Column::Str(s)) => s.with_str(|s|{
            let at=u32::try_from(pool.len()).ok()?;
            pool.extend_from_slice(&u32::try_from(s.len()).ok()?.to_le_bytes());
            pool.extend_from_slice(s.as_bytes());
            Some(at)
        }),
        None=>Some(0),
        _=>Some(1),
    };
    let accept=column(PropId::DropAccept)?;
    let reject=column(PropId::DropReject)?;
    let tag=match event { EventKind::Dragleave=>1, EventKind::Drop=>2,_=>0 };
    let mut a=[0u64;11];
    if input_k::ce_native_local_drop(&pool,accept,reject,wire.as_bytes(),tag,&mut a).unwrap()!=0 {
        return None;
    }
    let kind=&wire[..a[9] as usize];
    let data=&wire[(a[10]>>32) as usize..];
    let items=(0..a[10] as u32).map(|_|Value::record(vec![Value::Number(0.),Value::str(kind),Value::str(data)])).collect();
    let num=|i:usize|Value::Number(f64::from_bits(a[i]));
    Some(Value::record(vec![num(0),num(1),Value::list(vec![]),Value::Bool(a[3]!=0),
         Value::Bool(a[4]!=0),Value::Bool(a[5]!=0),Value::Bool(a[6]!=0),num(7),num(8),
         Value::list(vec![Value::str(kind)]),Value::list(items)]))
}

#[cfg(exact_native)]
pub(super) fn ce_reorder_parse(value:&str)->Option<exact_scene::ReorderDropPayload> {
    let mut text=[0u8;1024];
    let mut end=[0u32;5];
    if input_k::scene_parse_reorder_drop_payload(value.as_bytes(),&mut text,&mut end).unwrap()!=1 {return None}
    let s=|a:u32,b:u32|core::str::from_utf8(&text[a as usize..b as usize]).unwrap().to_owned();
    Some(exact_scene::ReorderDropPayload{item_key:s(0,end[0]),before_key:(end[4]!=0).then(||s(end[0],end[1])),
        from_list_id:s(end[1],end[2]),to_list_id:s(end[2],end[3])})
}
