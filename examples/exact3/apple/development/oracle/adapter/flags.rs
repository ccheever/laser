pub fn plan_flags(plan:&exact_plan::Plan)->u32 {
    let mut flags=ffi::dev_flags(exact_core_engine::dialog_commands_required(plan),
        exact_core_engine::back_guards_required(plan)).unwrap();
    for b in plan.bindings.iter() {
        match ffi::dev_binding(b.kind==exact_plan::BindingKind::Prop,b.id as u32).unwrap() {
            role @ (64|128)=>{
                if flags&4==0 && code_names_role(plan,b.expr,role){flags|=4}
            }
            value=>flags|=value
        }
    }
    for n in plan.nodes.iter() {
        for h in n.handlers.iter() {
            flags|=ffi::dev_submit(n.node_type as u32,plan.handler(h).event==exact_plan::EventKind::Submit).unwrap();
        }
    }
    flags
}

fn dev_info(cap:&exact_engine_api::CapabilityInfo)->[u64;5] {
    use exact_engine_api::{Kind,Recovery};
    let kind=match cap.kind {
        Kind::OneShot=>0, Kind::Subscription=>1,
        Kind::Durable(Recovery::Idempotent)=>2, Kind::Durable(Recovery::Unknown)=>3,
    };
    [cap.ticket,cap.session,cap.generation,cap.owner,kind]
}
