fn route_fields(mode:u32, raw:&str)->Vec<[usize;3]> {
    let mut spans=vec![0;3*(raw.len()+1)];
    let n=k::web_routing_fields(mode,raw.as_bytes(),&mut spans).unwrap();
    spans[..3*usize::try_from(n).unwrap()].chunks_exact(3)
        .map(|r|[r[0] as usize,r[1] as usize,r[2] as usize]).collect()
}
fn route_table_facts(plan:&Plan)->(u32,u32){
    let (mut patterns, mut ends, mut parents, mut flags)=(String::new(),vec![0],vec![],vec![]);
    for r in &plan.routes {
        patterns.push_str(plan.str(r.pattern));
        ends.push(patterns.len().try_into().unwrap());
        parents.push(r.parent.map_or(u32::MAX,|p|p.0));
        flags.push(bits(&[r.notfound,r.tab,r.presentation!=exact_plan::RoutePresentation::Push]));
    }
    let mut index=[0];
    let facts=k::web_routing_table(patterns.as_bytes(),&ends,&parents,&flags,(!plan.query_params.is_empty()) as u8,&mut index).unwrap();
    (facts.try_into().unwrap(),index[0])
}
fn multiple_roots(plan:&Plan)->bool {route_table_facts(plan).0&32!=0}

pub(crate) fn entry_frame(plan:&Plan,node:&exact_plan::NodesRow)->bool{
    let tags=[exact_plan::BindingKind::Prop as u32,exact_kernel_style::PropId::NavigationKey as u32,exact_plan::Opcode::LoadItem as u32];
    let mut rows=vec![];
    for b in node.bindings.iter().map(|id|plan.binding(id)) {
        for i in exact_plan::bytecode::instructions(plan.code(b.expr)).flatten() {
            rows.extend([b.kind as u32,b.id as u32,i.op as u32,(i.args[0]!=0) as u32]);
        }
    }
    k::web_routing_frame(&tags,&rows).unwrap()==1
}

fn route_operations(plan:&Plan)->u32 {
    use exact_plan::{Opcode,Stdlib};
    let router=plan.router.map_or(u32::MAX,|r|r.0);
    let tags=[Opcode::Call as u32,Opcode::StoreSlot as u32,Stdlib::Back as u32,Stdlib::Replace as u32,
        Stdlib::Select as u32,Stdlib::Reset as u32,Stdlib::Go as u32,Stdlib::Open as u32,router];
    let mut state=if plan.facts.development {15}else{0};
    let mut packet=vec![router,0,0];
    plan.each_code(&mut |code| {
        if state==127 {return}
        packet.truncate(3);
        for i in exact_plan::bytecode::instructions(plan.code(code)).flatten() {
            let fields=if i.op==Opcode::Record {plan.type_(exact_plan::TypesId(i.args[0] as u32)).fields.len}else{0};
            packet.extend([i.pc as u32,i.op as u32,i.args[0] as u32,i.args[1] as u32,i.args[2] as u32,fields]);
        }
        state=k::web_routing_ops(state,&tags,&packet[3..]).unwrap().try_into().unwrap();
        if state&128!=0 {
            let mut proof=[0;2];
            for (allow,out) in proof.iter_mut().enumerate(){
                packet[2]=allow as u32;
                assert_eq!(k::web_stores_live(&packet,&[],std::slice::from_mut(out)).unwrap(),1);
            }
            state=k::web_routing_live(state,proof[0],proof[1]).unwrap().try_into().unwrap();
        }
    });
    state
}
