use super::*;

pub(super) fn facts(plan: &CollectionPlan) -> u32 {
    let d = plan.declaration();
    let flags = [
        d.has_mapped_fields(), d.has_composite_key(), d.is_in_served_order(),
        d.has_projected_order(), plan.paging().is_some(), notebook_write_stamps(plan),
        d.served.is_some(),
    ];
    flags.iter().enumerate().map(|(i,b)| u32::from(*b)<<i).sum()
}

pub(super) fn schema(plan: &CollectionPlan) -> Result<Vec<u8>,String> {
    fn word(buf:&mut Vec<u8>, x:u32) { buf.extend(x.to_le_bytes()) }
    fn text(buf:&mut Vec<u8>, s:&str) {
        word(buf,s.len().try_into().unwrap());
        buf.extend(s.as_bytes())
    }
    let (p,d)=(plan.plan(),plan.declaration());
    let fields=p.type_(d.shape).fields;
    let second=d.served.as_ref().and_then(|s|s.second_key);
    let mut buf=Vec::new();
    for x in [facts(plan), fields.start, fields.len, d.key.0,
              second.map_or(u32::MAX,|f|f.0),
              plan.projected_order().map_or(u32::MAX,|(f,_)|f.0),
              u32::from(plan.projected_order().is_some_and(|(_,desc)|desc))] {
        word(&mut buf,x);
    }
    text(&mut buf,&d.name);
    for ((id,kind),entity) in fields.iter().zip(row_fields(p,d)?).zip(&d.entities) {
        let f=p.field(id);
        let members=p.type_(f.ty).fields;
        word(&mut buf,match kind.kind { TypeKind::Number=>2,TypeKind::Bool=>3,_=>4 });
        word(&mut buf,u32::from(kind.optional));
        text(&mut buf,p.str(f.name));
        text(&mut buf,entity);
        word(&mut buf,members.len);
        for member in members.iter() { text(&mut buf,p.str(p.field(member).name)); }
    }
    Ok(buf)
}
