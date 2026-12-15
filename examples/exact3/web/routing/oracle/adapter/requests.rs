fn flags(t: Transport) -> u32 {
    t.startup as u32 | (t.development as u32)<<1 | (t.keyed as u32)<<2 | (t.mutations as u32)<<3
        | (t.app_mutations as u32)<<4 | (t.modules as u32)<<5
}

pub(crate) fn attach_launch(startup: bool) -> String {
    k::write("attach",320,|dst| k::web_routing_attach(startup as u8,dst)).unwrap()
}

pub(crate) fn startup_activation(js: &mut String, launch: bool, development: bool, scroll: bool,
    restore_controls: bool, cold_press: bool, guards: bool, cold_patch: bool, keep_hydration: bool,
    controls: &crate::control::Hooks) {
    let mut cold=String::new();
    let mut refused=String::new();
    let flags=[launch,development,scroll,restore_controls,cold_press,guards,cold_patch,keep_hydration,
        controls.ordinary,controls.activates_early()].iter().rev().fold(0,|n,b| 2*n+*b as u32);
    let actions=k::web_routing_controls(flags).unwrap();
    if actions&1!=0 {crate::control::admission::writer();}
    if actions&2!=0 {controls.finish_adoption(&mut cold,cold_press,"true");}
    if actions&4!=0 {
        crate::control::admission::writer();
        controls.finish_adoption(&mut refused,cold_press,"refused");
    }
    js.push_str(&k::write("startup",4096,|dst| k::web_routing_startup(flags,cold.as_bytes(),refused.as_bytes(),dst)).unwrap());
}

pub(crate) fn wire_transport(source: &str, launch: bool, transport: Transport, normalized: bool, keep_headers: bool) -> Result<String,String> {
    let mut detail=[0];
    let mask=flags(transport) | (launch as u32)<<6 | (normalized as u32)<<7 | (keep_headers as u32)<<8;
    k::write("wire",source.len()+8192,|dst| k::web_route_requests_emit(source.as_bytes(),mask,&mut detail,dst))
        .map_err(|_| match detail[0] {
            8=>"Restore both request retirement hooks".to_owned(),
            n=>format!("event attachment needs exactly one \"/*request.{}*/\" hook; restore the DOM attachment seam",
              ["","factory","encode","transport","startup","grant","send","decode"][n as usize])
        })
}

fn launch_template(template:&str,development:bool,compares:bool)->Result<String,String>{
    let mask=development as u32 | (compares as u32)<<1;
    k::write("boot",template.len(),|dst| k::web_routing_boot_checked(template.as_bytes(),mask,dst)).map_err(|n|{
        let key=["/*work{*/","/*}work*/","/*args{*/","/*}args*/","/*}else{*/"][(-4-n) as usize];
        format!("Restore the launch alternatives: {key}")
    })
}

fn transport_with_headers(template:&str,shared:bool,normalized:bool,startup:bool,keep_headers:bool)->Result<String,String>{
    let mask=shared as u32 | (normalized as u32)<<1 | (startup as u32)<<2 | (keep_headers as u32)<<3;
    k::write("sender",template.len()+512,|dst| k::web_routing_sender_checked(template.as_bytes(),mask,dst)).map_err(|n|match n {
        -6..=-4=>format!("Restore the transport reply alternatives: {}",["/*reply{*/","/*}else{*/","/*}reply*/"][(-4-n) as usize]),
        -7=>"Restore the transport keep-headers markers".into(),
        -10..=-8=>format!("event attachment needs exactly one \"/*request.{}*/\" hook; restore the DOM attachment seam",
            ["options","dispatch","finish"][(-8-n) as usize]),
        _=>panic!("malformed transport alternative")
    })
}

fn own_params(table:&exact_route::Table,route:usize)->Vec<u16> {
    let mut text=String::new();
    let mut ends=Vec::new();
    for item in &table.routes {
        if !item.notfound {text.push_str(&item.pattern);}
        ends.push(text.len() as u32);
    }
    let mut rows=vec![0;3*text.len()];
    let n=k::web_routing_names(text.as_bytes(),&ends,route as u32,&mut rows,&mut [0]).unwrap();
    rows[..3*usize::try_from(n).unwrap()].chunks_exact(3).map(|r|r[2] as u16).collect()
}
