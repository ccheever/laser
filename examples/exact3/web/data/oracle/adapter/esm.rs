pub(crate) fn runtime(plan:&Plan)->String {
    let module=&plan.facts.app_module;
    let mut store=Vec::new();
    let mut spans=Vec::new();
    for name in &module.exports {
        if let Some(row)=plan.module_named(name) {
            for s in [name.as_str(),plan.str(row.extension),plan.str(row.declared)]{
                spans.extend([store.len() as u32,s.len() as u32]);
                store.extend(s.as_bytes());
            }
        }
    }
    let mut dst=vec![0;(8192+6*(store.len()+module.asset_path.len())+128*spans.len()).min(u32::MAX as usize)];
    let n=k::web_data_runtime(module.asset_path.as_bytes(),&store,&spans,module.exports.len() as u32,
        module.local_imports,crate::resource::sources::keyed(plan),!plan.resource_pages.is_empty(),
        page_calls(plan),&mut dst).unwrap();
    finish(dst,n)
}

fn finish(mut dst:Vec<u8>,n:i64)->String {
    assert!(n>=0 && n as usize<=dst.len());
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}

pub(crate) fn wire(plan:&Plan,runtime:String,delivery:bool)->Result<String,String>{
    let mut dst=vec![0;(runtime.len()*2+512).min(u32::MAX as usize)];
    let mut detail=[0];
    let n=k::web_data_wire(runtime.as_bytes(),enabled(plan),delivery,crate::resource::sources::keyed(plan),
        !plan.resource_pages.is_empty(),crate::routes::repeat_page_gates(plan),&mut dst,&mut detail).unwrap();
    if n==-3 {
        let anchor=["","function gates(){","resources.forEach((f,family)=>{","r.entries||r.platform",
            "do{changed=false;for(const [index,r]of resources.entries()){","function release(){"][detail[0] as usize];
        return Err(format!("event attachment needs exactly one {anchor:?} hook; restore the DOM attachment seam"))
    }
    Ok(finish(dst,n))
}

pub(crate) fn wire_route_gates(head:String,repeat:bool)->String{
    let mut dst=vec![0;(head.len()+256).min(u32::MAX as usize)];
    let n=k::web_data_wire_route_gates(head.as_bytes(),repeat,&mut dst).unwrap();
    finish(dst,n)
}
