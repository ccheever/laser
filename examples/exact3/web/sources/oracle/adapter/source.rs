use web_sources_abi as k;

fn write_k(size: usize, mut call: impl FnMut(&mut [u8]) -> Result<i64,k::LaserError>) -> Checked<String> {
    let mut buf = vec![0; size.max(128)];
    loop {
        let n = call(&mut buf).expect("K emission trapped");
        if n == -1 {
            buf.resize(buf.len().checked_mul(2).unwrap(), 0);
            continue;
        }
        if n < 0 {
            let mut message = [0;512];
            let size = k::web_sources_error(n, &mut message).unwrap();
            assert!(size > 0, "unexpected K result {n}");
            return Err(String::from_utf8(message[..size as usize].into()).unwrap());
        }
        return Ok(String::from_utf8(buf[..n as usize].into()).unwrap());
    }
}

pub(crate) fn selected(plan: &Plan, pointer: exact_plan::StrId, value: &str) -> String {
    write_k(128, |out| k::web_sources_selected(plan.str(pointer).as_bytes(),value.as_bytes(),out)).unwrap()
}

pub(crate) fn carrier(row: Carrier) -> Result<(), &'static str> {
    match k::web_sources_carrier(row as u8).unwrap() {
        0 => Ok(()),
        1 => {
            static MESSAGE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
            Err(MESSAGE.get_or_init(|| write_k(256, k::web_sources_carrier_error).unwrap()))
        }
        _ => unreachable!(),
    }
}

pub(crate) fn helpers(plan:&Plan) -> String {
    let pointer=plan.fetches.iter().any(|f| !plan.str(f.pointer).is_empty());
    write_k(2048,|out|k::web_sources_helpers(pointer as u8,request_helpers(plan) as u8,out)).unwrap()
}

pub(crate) fn request_mount(template:&str,plan:&Plan) -> Checked<String> {
    let rows=plan.resources.iter().map(|r| platform(plan,r) as u8
        | ((crate::world::resource(plan,r) as u8)<<1)
        | ((crate::app_data::esm::resource(plan,r) as u8)<<2)).collect::<Vec<_>>();
    write_k(template.len()+64,|out|
        k::web_sources_request_mount(template.as_bytes(),plan.mutations.len() as u32,&rows,out))
}

fn scalar_gate_rows(plan:&Plan, runtime:&str) -> Checked<String> {
    write_k(runtime.len()+256, |out| k::web_sources_scalar_gate_rows(runtime.as_bytes(),
        platforms(plan) as u8,plan.facts.worlds.enabled() as u8,crate::app_data::esm::enabled(plan) as u8,
        crate::routes::repeat_page_gates(plan) as u8,out))
}

fn spent(plan:&Plan,runtime:String,reuse:bool,instances:&crate::routes::InstanceSlots<'_>,late:bool) -> Checked<String> {
    let mutations=plan.mutations.iter().map(|m| (!m.refreshes.is_empty()) as u8
        | (((m.mode==exact_plan::MutationMode::Queue) as u8)<<1)
        | ((m.then.is_some() as u8)<<2)).collect::<Vec<_>>();
    write_k(runtime.len()+1024, |out| k::web_sources_spent(runtime.as_bytes(), retry_turn(plan) as u8,
        reuse as u8,crate::admission::clock::enabled(plan) as u8,read_only(plan) as u8,
        keyed(plan) as u8,(!plan.fetches.is_empty()) as u8,crate::viewport_list::enabled(plan) as u8,
        instances.ordinary as u8,instances.keeps() as u8,late as u8,plan.facts.binding_graph.get() as u8,&mutations,out))
}

fn wire_unhandled_failure_log(plan:&Plan,runtime:String) -> Checked<String> {
    use exact_plan::{Opcode,Operand};
    let mut flags=plan.resources.iter().enumerate().map(|(i,r)|
        (platform(plan,r)||crate::world::resource(plan,r)) as u8
        | ((crate::app_data::esm::resource(plan,r) as u8)<<1)
        | ((plan.pagination(exact_plan::ResourcesId(i as u32)).is_some() as u8)<<2)).collect::<Vec<_>>();
    plan.each_code(&mut |body| {
        for ins in exact_plan::bytecode::instructions(&plan.code[body.offset as usize..(body.offset + body.len) as usize]).flatten() {
            let bit=match ins.op {
                Opcode::FailedResource | Opcode::FailureResource=>8,
                Opcode::FailedMoreResource | Opcode::FailureMoreResource=>16,
                _=>continue
            };
            for (operand,arg) in ins.op.operands().iter().zip(ins.args) {
                if *operand==Operand::Idx("resources") { flags[arg as usize]|=bit; }
            }
        }
    });
    write_k(runtime.len()+512, |out| k::web_sources_log(runtime.as_bytes(),&flags,
        keyed(plan) as u8,out,&mut vec![0;out.len()]))
}

pub(crate) fn wire(plan:&Plan,runtime:String,instances:&crate::routes::InstanceSlots<'_>,
                   late:bool,development:bool) -> Checked<String> {
    use crate::app_data::esm;
    let reads=read_only(plan) as u8;
    let family=keyed(plan);
    let pages=!plan.resource_pages.is_empty();
    let platform=platforms(plan) as u8;
    let world=plan.facts.worlds.enabled() as u8;
    let app=esm::enabled(plan) as u8;
    let routed=k::web_sources_routed(crate::routes::activated(plan,development) as u8,
        pages as u8,retry_turn(plan) as u8,reads,family as u8,app,platform,world).unwrap();
    let modules=plan.resources.iter().any(|r| !r.each.is_empty() && esm::resource(plan,r));
    let depends=family && !pages && plan.resources.iter().any(|r|
        r.each.is_empty() && !esm::resource(plan,r) && r.args.iter().any(|a|
            crate::active::depends(plan,plan.arg(a).expr)));
    let mut runtime=write_k(runtime.len()+4096,|out|k::web_sources_emit(runtime.as_bytes(),reads,
        routed as u8,family as u8,pages as u8,modules as u8,depends as u8,platform,world,app,
        crate::routes::repeat_page_gates(plan) as u8,out,&mut vec![0;out.len()]))?;
    runtime=platform_wire(plan,runtime)?;
    if !routed { runtime=crate::mutation::guard_gates(plan,runtime,family)?; }
    if pages { runtime=pages::wire(runtime,family,esm::page_calls(plan))?; }
    let (names,offsets)=strings(graphql(plan));
    runtime=write_k(runtime.len()+512,|out|k::web_sources_graphql(runtime.as_bytes(),&names,&offsets,out))?;
    if development { runtime=wire_unhandled_failure_log(plan,runtime)?; }
    let rich=extended(plan);
    let runtime=spent(plan,runtime,!rich||request_helpers(plan)||family||pages,instances,late)?;
    if !rich { return Ok(runtime); }
    let (data,offsets)=strings(plan.fetches.iter().map(|f|plan.str(f.pointer)));
    write_k(runtime.len()+512,|out|k::web_sources_finish(runtime.as_bytes(),&data,&offsets,out))
}

pub(crate) fn decode(plan:&Plan,ty:TypesId,value:&str,path:Option<&str>)->Checked<String> {
    decode_reply(plan,ty,value,path,false)
}

fn decode_reply(plan:&Plan,ty:TypesId,value:&str,path:Option<&str>,page:bool)->Checked<String> {
    let t=Types::new(plan);
    let structured=transactional(plan)||plan.facts.development||crate::routes::enabled(plan);
    let mut mark=[0];
    let result=write_k(1024, |out|k::web_sources_decode(ty.0,&t.rows,&t.fields,&t.offsets,&t.names,
        value.as_bytes(),path.unwrap_or_default().as_bytes(),path.is_some() as u8,extended(plan) as u8,
        structured as u8,page as u8,out,&mut vec![0;out.len()],&mut mark));
    if mark[0]!=0 {plan.facts.list_maximum.set(true);}
    result
}

pub(crate) fn carried(plan:&Plan,f:&exact_plan::FetchesRow)->bool {
    let (names,offsets)=strings(plan.fetch_parts(f.params).map(|(name,_)|name));
    let kinds=plan.sources[f.source.0 as usize].params.iter()
        .map(|id|plan.type_(plan.source_params[id.0 as usize].ty).kind as u32).collect::<Vec<_>>();
    let status=k::web_sources_carried(plan.str(f.origin).as_bytes(),plan.str(f.pointer).as_bytes(),
        plan.str(f.body).as_bytes(),&names,&offsets,&kinds,f.headers.len).unwrap();
    assert!(status>=0);
    status==1
}

pub(crate) fn request(plan:&Plan,f:&exact_plan::FetchesRow)->Checked<String> {
    let mut t=Types::new(plan);
    let (headers,cuts)=strings(plan.fetch_parts(f.headers).flat_map(|(n,v)|[n,v]));
    let start=plan.sources[f.source.0 as usize].params.start as usize;
    for (i,(name,_)) in plan.fetch_parts(f.params).enumerate() {
        t.fields.push(plan.source_params[start+i].ty.0);
        t.names.extend_from_slice(name.as_bytes());
        t.offsets.push(t.names.len().try_into().unwrap());
    }
    write_k(1024, |out|k::web_sources_request(plan.str(f.method).as_bytes(),plan.str(f.url).as_bytes(),
        plan.str(f.origin).as_bytes(),plan.str(f.body).as_bytes(),plan.str(f.document).as_bytes(),
        &headers,&cuts,f.params.len,&t.rows,&t.fields,&t.offsets,&t.names,out,
        &mut vec![0;out.len()],&mut vec![0;out.len()]))
}
