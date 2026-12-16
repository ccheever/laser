pub(crate) fn reduce(plan:&Plan,roots:impl Iterator<Item=Code>,mode:u32,first:&str)->(usize,Vec<u8>){
    let roots:Vec<_>=roots.map(plan_view::pack).collect();
    let view=plan_view::code(plan);
    let slots:Vec<_>=plan.slots.iter().flat_map(|s|[plan.type_(s.ty).kind as u8,s.persist as u8]).collect();
    reduce_codes(mode,&plan.code,&roots,&view.derives,&view.resources,&view.args,&view.pages,&slots,first)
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
