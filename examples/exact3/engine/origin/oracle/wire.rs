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
    fn text(buf:&mut Vec<u8>, s:&str, collection:&str) -> Result<(),String> {
        let length=||format!("collection {:?}: {:?}",collection,records::Invalid::Length);
        let size=u32::try_from(s.len()).map_err(|_|length())?;
        if buf.len() as u64+4+u64::from(size)>u64::from(u32::MAX) { return Err(length()) }
        word(buf,size);
        buf.extend(s.as_bytes()); Ok(())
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
    text(&mut buf,&d.name,&d.name)?;
    for ((id,kind),entity) in fields.iter().zip(row_fields(p,d)?).zip(&d.entities) {
        let f=p.field(id);
        let members=p.type_(f.ty).fields;
        word(&mut buf,match kind.kind { TypeKind::Number=>2,TypeKind::Bool=>3,_=>4 });
        word(&mut buf,u32::from(kind.optional));
        text(&mut buf,p.str(f.name),&d.name)?;
        text(&mut buf,entity,&d.name)?;
        word(&mut buf,members.len);
        for member in members.iter() { text(&mut buf,p.str(p.field(member).name),&d.name)?; }
    }
    if u32::try_from(buf.len()).is_err() {
        return Err(format!("collection {:?}: {:?}",d.name,records::Invalid::Length));
    }
    Ok(buf)
}

pub(super) fn kinds(fields:&[RowField])->Vec<u8> {
    fields.iter().map(|f| {
        let tag=match f.kind {TypeKind::Number=>2,TypeKind::Bool=>3,TypeKind::String=>4,_=>0};
        tag+8*u8::from(f.optional)
    }).collect()
}
pub(super) fn tags(row:&Row)->Vec<u8> {
    use records::Value::*;
    row.fields.iter().map(|v|match v {
        Null=>0,Unsigned(_)=>1,Signed(_)=>2,Number(_)=>3,Boolean(_)=>4,Text(_)=>5,Bytes(_)=>6
    }).collect()
}

pub(super) fn elems(plan:&Plan)->Vec<u32> {
    plan.types.iter().map(|t|match (t.kind,t.elem) {
        (TypeKind::List,Some(id))=>id.0,_=>u32::MAX
    }).collect()
}

pub(super) fn instructions(opened:&CollectionPlan)->Vec<u8> {
    use exact_plan::units::Units;
    let mut ops=vec![];
    opened.each_unit(&mut |code|{
        for instruction in exact_plan::bytecode::instructions(opened.plan().code(code)){
            let instruction=instruction.expect("admitted instruction");
            ops.extend([instruction.op as u8,instruction.args[0] as u8]);
        }
    });
    ops
}
