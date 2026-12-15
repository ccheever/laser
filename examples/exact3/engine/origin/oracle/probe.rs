use super::*;
use std::io::Write as IoWrite;

pub(super) fn emit(line: String) {
    let mut file=std::fs::OpenOptions::new().create(true).append(true)
        .open(std::env::var_os("EO_TRACE").unwrap()).unwrap();
    file.write_all(format!("{line}\n").as_bytes()).unwrap();
}
pub(super) fn hex(s:&[u8])->String {
    s.iter().map(|b| format!("{b:02x}")).collect()
}

pub(super) fn observe(plan:&CollectionPlan, app:&str) {
    let Ok(schema)=wire::schema(plan) else {return};
    let Ok(d)=descriptor(plan,app) else {return};
    let c=&d.collections[0];
    let mut v=vec![c.id,c.shape,c.version,c.fields.len() as u32,
        c.primary.len() as u32,c.primary[0],c.primary.get(1).copied().unwrap_or(0),
        c.order.len() as u32,c.order[0].field,u32::from(c.order[0].descending),
        c.order.get(1).map_or(0,|x|x.field),d.sources.first().map_or(0,|s|s.id),
        c.prefix_len as u32, c.holding as u32];
    for f in c.fields {v.extend([f.number,f.scalar as u32,u32::from(f.nullable)])}
    emit(format!("catalog {} {} {}",hex(&schema),hex(app.as_bytes()),hex(&v.into_iter().flat_map(u32::to_le_bytes).collect::<Vec<_>>())));
}
