#[cfg(test)]
pub(super) fn sample_instances() {
    use crate::history_input::Input;
    for (s,from,to) in [
        ("slotX + slot0 + slo","slot0","hit"),
        ("slotX","slot0","wrong"),
        ("x + slot0","slot0","atEnd"),
        ("s0+s00+as0+s0$+s0+λs0+s0β","s0","x"),
        ("'s0' + \"x\\\"s0\" + `\\`s0` + s0","s0","🕊"),
        ("s0 + 's0","s0",""),
        ("write(7,a) + write(7,b)","write(7,","routeWrite(7,k,"),
        ("aα + α + α2 + α","α","x"),
    ] {
        let mut input=Input::default();
        for item in [s,from,to] {input.text(item);}
        input.record("route_instances", code_replace(s,from,to).as_bytes());
    }
}
#[cfg(test)]
pub(super) fn sample_depths(plan:&Plan) {
    use crate::history_input::Input;
    let slots=InstanceSlots::select(plan,true,true).unwrap();
    // DEPTH
    let route_enabled=enabled(plan);
    // LOCALS
    let mut expected=vec![framed_slots as u8,locals as u8];
    expected.extend(json!(depths).to_string().bytes());
    Input::depths(plan,&slots,route_enabled).record("instance_depths",&expected);
}
