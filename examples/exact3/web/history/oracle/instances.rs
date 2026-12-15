#[cfg(test)]
pub(super) fn sample_instances() {
    use crate::history_input::Input;
    for (s,from,to) in [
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
