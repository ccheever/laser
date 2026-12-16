include!("reference.rs");

fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}
fn vector(op: &str, flags: u32, s: &str, name: &str, output: &str) {
    println!("{op}\t{flags}\t{}\t{}\t{}", hex(s), hex(name), hex(output));
}
fn main() {
    transport_vectors();
    let select = |s: &str, name: &str| {
        for yes in [false, true] {
            vector("select", yes as u32, s, name, &select_template(s, name, yes));
        }
    };
    for name in ["mixed-kept","owner-kept"] {
        select(include_str!("route-instances.js"),name);
    }
    for name in ["fallback","tabs"] {
        let s=include_str!("route-session.js");
        select(s,name);
        select(&select_template(s,"fallback",true),name);
    }
    select("","");
    select("λ/*x{*/東京/*}else{*/🦊/*}x*/","x");
    select("/*{*//*}else{*//*}*/","");
    let mut seed = 0x1020abcu32;
    for _ in 0..12 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let key = format!("x{seed}");
        select(&format!("/*{key}{{*/a/*}}else{{*/b/*}}{key}*/z").repeat(1+(seed%4) as usize), &key);
    }
}

fn transport_vectors() {
    use requests::*;
    let wire = "/*request.factory*//*request.encode*//*request.transport*//*request.startup*//*request.grant*//*request.send*//*request.decode*/entry.controller/*request.retire*/.abort();entry.controller/*request.retire*/.abort();";
    let full = include_str!("mutation.js");
    let caller = |s: &str, f: u32| {
        let bit=|m: u32| f&m!=0;
        let t=Transport{startup:bit(1), development:bit(2), keyed:bit(4), mutations:bit(8), app_mutations:bit(16), modules:bit(32)};
        vector("wire",f,s,"",&wire_transport(s,bit(64),t,bit(128),bit(256)).unwrap_or_else(|_|"REFUSE".into()));
    };
    for f in [0,1,2,5,7,8,16,31,32,44,63,64,65,69,72,79,83,99,127,128,129,140,255,256,257,321,384,385,511] { caller(wire,f); }
    caller(full,192);
    for key in ["factory","encode","transport","startup","grant","send","decode","retire"] {
        let key=format!("/*request.{key}*/");
        for n in [0,2] { caller(&wire.replacen(&key,&key.repeat(n),1),192); }
    }
    let sender=include_str!("request-transport.js");
    let emit=|s:&str,f:u32| vector("sender",f,s,"",&transport_with_headers(s,f&1!=0,f&2!=0,f&4!=0,f&8!=0).unwrap_or_else(|_|"REFUSE".into()));
    for f in 0..16 { emit(sender,f); }
    let (start,end)=("/*keep-headers{*/","/*}keep-headers*/");
    let reversed=sender.replace(start,"@KEEP@").replace(end,start).replace("@KEEP@",end);
    for f in [8,0] {
        let result=std::panic::catch_unwind(|| transport_with_headers(&reversed,false,false,false,f==8));
        assert!(result.is_err());
        vector("sender_checked",f,&reversed,"","PANIC");
        vector("sender_checked",f,sender,"",&transport_with_headers(sender,false,false,false,f==8).unwrap());
    }
    for key in ["/*request.options*/","/*request.dispatch*/","/*request.finish*/","/*reply{*/","/*}reply*/","/*}else{*/","/*keep-headers{*/","/*}keep-headers*/"] {
        for n in [0,2] { emit(&sender.replacen(key,&key.repeat(n),1),3); }
    }
    let boot=include_str!("route-request-launch.js");
    let launch=|s:&str,f:u32| vector("boot",f,s,"",&launch_template(s,f&1!=0,f&2!=0).unwrap_or_else(|_|"REFUSE".into()));
    for f in 0..4 { launch(boot,f); }
    for key in ["/*work{*/","/*}work*/","/*args{*/","/*}args*/","/*}else{*/"] {
        for n in [0,2] { launch(&boot.replacen(key,&key.repeat(n),1),3); }
    }
    for f in 0..2 { vector("attach",f,"","",&attach_launch(f!=0)); }
}
