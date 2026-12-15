pub(crate) fn reduce(plan:&Plan,roots:impl Iterator<Item=Code>,mode:u32,first:&str)->(usize,Vec<u8>){
    let pack=|c:Code| (u64::from(c.offset)<<32)|u64::from(c.len);
    let roots:Vec<_>=roots.map(pack).collect();
    let derives:Vec<_>=plan.derives.iter().map(|d|pack(d.body)).collect();
    let rows:Vec<_>=plan.resources.iter().flat_map(|r|[r.name.0,r.args.start,r.args.len,r.gate.start,r.gate.len,r.each.start,r.each.len]).collect();
    let args:Vec<_>=plan.args.iter().map(|a|pack(a.expr)).collect();
    let pages:Vec<_>=plan.resource_pages.iter().flat_map(|p|[u64::from(plan.resource(p.resource).name.0),pack(p.query_key_expr),pack(p.next_expr)]).collect();
    let slots:Vec<_>=plan.slots.iter().flat_map(|s|[plan.type_(s.ty).kind as u8,s.persist as u8]).collect();
    reduce_codes(mode,&plan.code,&roots,&derives,&rows,&args,&pages,&slots,first)
}
pub(crate) fn extended(plan: &Plan, code: Code) -> bool {
    reduce(plan,std::iter::once(code),0,"").0!=0
}
pub(crate) fn refusals(plan: &Plan, code: Code, first:String)->String {
    String::from_utf8(reduce(plan,std::iter::once(code),2,&first).1).unwrap()
}
fn known_refusal(plan: &Plan, i:&Instruction)->Option<String> {
    let id=i.args[0] as usize;
    let slot=plan.slots.get(id).map(|s|(plan.type_(s.ty).kind as u8,s.persist)).unwrap_or((255,false));
    known_text(i.op as u32,i.args[0] as u32,i.number.to_bits(),slot.0,slot.1)
}
