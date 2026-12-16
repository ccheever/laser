use exact_plan::Plan;
use std::path::Path;
use std::io::Write;
use serde_json::json;

fn save(row:serde_json::Value) {
    let mut out=std::fs::OpenOptions::new().append(true).create(true)
        .open(std::env::var_os("CE_DIRECT").unwrap()).unwrap();
    writeln!(out,"{row}").unwrap();
}

fn uses(p:&Plan) -> bool {
    use exact_core_plan::AdmissionSite as S;
    let mut nodes=Vec::new();
    for n in p.nodes.iter() {
        nodes.extend([u32::from(n.node_type),n.parent.map_or(u32::MAX,|x|x.0),u32::MAX,
            n.bindings.start,n.bindings.len,n.handlers.start,n.handlers.len]);
    }
    let events=p.handlers.iter().map(|h|h.event as u8).collect::<Vec<_>>();
    let mut bindings=Vec::new();
    for b in p.bindings.iter() {
        bindings.extend([((b.kind as u32)<<16)|u32::from(b.id),b.expr.offset,b.expr.offset+b.expr.len]);
    }
    let sites=exact_core_link::refresh_sites(p).flat_map(|site| match site {
        S::Handler(n,id)=>[0,n.0,id.0], S::NodeBinding(n,id)=>[1,n.0,id.0], _=>unreachable!(),
    }).collect::<Vec<_>>();
    let flag=exact_core_link::plan_uses_refresh(p);
    let missing=exact_core_link::admit(p).unwrap().missing;
    let errors=missing.contains_key("handlers.refresh-target") as u32
        +2*missing.contains_key("prop.refreshing-target") as u32;
    save(json!(["refresh",nodes,bindings,events,p.code.as_ref(),sites,flag,errors]));
    flag
}
