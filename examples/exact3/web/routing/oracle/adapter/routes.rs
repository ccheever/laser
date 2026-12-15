pub(crate) fn select_template(rest: &str, choice: &str, selected: bool) -> String {
    k::write("select",rest.len(),|dst| k::web_routing_select(rest.as_bytes(),choice.as_bytes(),selected as u8,dst)).unwrap()
}

fn checked_route_hooks(script: String, hooks: &[(&str,&str)]) -> Result<String,String> {
    hooks.iter().try_fold(script, |s,&(key,value)|
        k::write("hook",s.len()+value.len(),|dst| k::web_routing_hook(s.as_bytes(),key.as_bytes(),value.as_bytes(),dst))
            .map_err(|_|format!("event attachment needs exactly one {key:?} hook; restore the DOM attachment seam")))
}
