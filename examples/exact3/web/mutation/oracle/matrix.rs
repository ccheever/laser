#![allow(dead_code)]
include!("siblings.rs");
mod k { include!(env!("BINDINGS")); }
type Checked<T> = Result<T,String>;
struct Plan {
    flags:u32,
    component_uses:Vec<()>,
    resource_pages:Vec<()>,
}
struct Paint {install_ranges:bool}
struct Census {
    flags:u32,
    session_selection:bool,
    editable_button_layout:bool,
    paint:Option<Paint>,
    sites:Vec<std::collections::BTreeMap<String,bool>>,
}
impl Census {
    fn uses_omitted_style_reader(&self)->bool{self.flags&512!=0}
}
mod active { pub(crate) use crate::events; }
mod window_mode {pub(super) fn enabled(p:&crate::Plan)->bool{p.flags&1!=0}}
mod mode {pub(super) fn retained(p:&crate::Plan)->bool{p.flags&2!=0}}
mod leaf_updates {pub(super) fn enabled(p:&crate::Plan)->bool{p.flags&4!=0}}
mod resource {
    pub mod sources {pub(crate) fn keyed(p:&crate::Plan)->bool{p.flags&128!=0}}
}
mod stock {
    use super::*;
    include!("private.rs");
    fn can_cycle_gates(p:&Plan)->bool{p.flags&16!=0}
    pub(super) fn routed(p:&Plan,s:&str,visit:bool,local:bool)->Checked<String>{
        route_turn(p,s.into(),visit,local)
    }
}
include!("stock.rs");

fn plan(flags:u32)->Plan {
    Plan {flags,component_uses:vec![();((flags>>3)&1) as usize],
        resource_pages:vec![();((flags>>1)&1) as usize]}
}
fn host(flags:u32)->Checked<String>{
    let c=Census {
        flags,session_selection:flags&16!=0,editable_button_layout:flags&2048!=0,
        paint:Some(Paint{install_ranges:flags&1024!=0}),
        sites:if flags&64==0 {vec![]}else{vec![std::collections::BTreeMap::from([("tuple".into(),true)])]},
    };
    stock::host_runtime(&plan(flags),flags&256!=0,&c,flags&32!=0)
}
fn row(name:&str, flags:&[u32], s:&str, result:Checked<String>){
    fn hex(s:&str)->String{s.bytes().map(|b|format!("{b:02x}")).collect()}
    let (tag,value)=match result{Ok(s)=>("Ok",s),Err(e)=>("Err",e)};
    println!("{name}\t{}\t{}\t{tag}\t{}",flags.iter().map(u32::to_string).collect::<Vec<_>>().join(","),hex(s),hex(&value));
}
fn cases(){
    for f in [0,1,2,3,4,6,7,8,16,24,32,66,128,256,512,1024,2048,3072,4095] {
        row("host_emit",&[f],"",host(f));
    }
    for f in 0..8 {
        let p=plan(16+(f&1)*128+(f&2));
        let head=if f&1==1{"let changed;\n  do{changed=false;"}else{"let changed;do{changed=false;"};
        let text=format!("α{head}}}while(changed);β");
        for src in [text.clone(),text.replace(head,""),text.replace(head,&head.repeat(2)),
            text.replace("}while(changed);",""),text.clone()+"}while(changed);",text.clone()+"r.entries||r.platform"] {
            row("guard_gates",&[1,f&1,(f>>1)&1],&src,stock::guard_gates(&p,src.clone(),f&1!=0));
        }
        let local=f&2!=0;
        let prepare=if local{"/*route.prepare*/"}else{"sync();gates();"};
        let text=format!("{prepare}commitView();function commitView(){{patch(r,prepared);}}return {{slots:read(),restore(saved.slots);");
        for src in [text.clone(),text.replace(prepare,""),text.clone()+prepare] {
            row("route_turn",&[f>>2,(f>>1)&1,f&1],&src,stock::routed(&p,&src,f&4!=0,local));
        }
    }
    for len in [131071,131072,131073] {
        let src="x".repeat(len-4)+"'\\''";
        row("inspector",&[0],&src,Ok(stock::inspector_sites(src.clone())));
    }
}

fn check(input:&str, want:Checked<String>, n:i64, dst:&[u8]) {
    if n<0 {
        let mut error=[0;512];
        let len=k::web_mutation_error(n,&mut error).unwrap();
        assert!(len>=0,"status {n} for {input:?}");
        assert_eq!(want.unwrap_err().as_bytes(),&error[..len as usize],"{input:?}");
    } else {
        assert_eq!(want.unwrap().as_bytes(),&dst[..n as usize],"{input:?}");
    }
}

fn main(){
    if std::env::args().nth(1).unwrap()=="cases"{return cases()}
    let mut d=vec![0;65536];
    let row=[0,0,0,0,0,7,0,0,0];
    for n in 0..=row.len() {
        let status=k::web_mutation_actions(&[], &row[..n], &[], &[], &[], &[], &[], &mut d).unwrap();
        assert_eq!(status, if n%5==0 {0} else {-3}, "action width {n}");
    }
    let src="let changed;do{changed=false;}while(changed);";
    let want=stock::guard_gates(&plan(16),src.into(),false).unwrap();
    assert_eq!(want.len(),127);
    for size in 126..=128 {
        let n=k::web_mutation_guard_gates(src.as_bytes(),1,0,0,&mut d[..size]).unwrap();
        if size<want.len(){assert_eq!(n,-1)}else{check(src,Ok(want.clone()),n,&d);}
    }
    for flags in 0..4096 {
        let n=k::web_mutation_host_emit(flags,&mut d).unwrap();
        check(&flags.to_string(),host(flags),n,&d);
        let keys=if flags&64!=0 {b"xxtuple"}else{b"tuplesx"};
        let n=k::web_mutation_site_host(flags&!64,keys,&[2,7],&mut d).unwrap();
        check(&flags.to_string(),host(flags),n,&d);
    }
    let mut seed=0x5eed147au32;
    let mut bad=0;
    let mut count=0;
    for _ in 0..1_000_000 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let a=(seed&1) as u8;
        let b=((seed>>4)&1) as u8;
        let c=((seed>>9)&1) as u8;
        let p=plan((seed&!130)+128*u32::from(b)+2*u32::from(c));
        let mut s=String::new();
        for shift in [10,13,16,19,22,25,28] {
            s.push_str(["","'\n","漢","\0\\","*/","-->", "𝄞", "\u{2029}"][((seed>>shift)&7)as usize]);
        }
        let gates=vec![s.clone();(seed%4) as usize];
        let n=k::web_mutation_gate(a,gates.len() as u32,s.as_bytes(),s.as_bytes(),s.as_bytes(),&mut d).unwrap();
        check(&s,Ok(if a==0{resource_gate(&gates,&s)}else{keyed_gate(&gates)}),n,&d);
        let n=k::web_mutation_inspector(s.as_bytes(),&mut d).unwrap();
        check(&s,Ok(stock::inspector_sites(s.clone())),n,&d);
        let hook=if a==0{"/*reply.recovery*/"}else{"/*reply.host*/"};
        let r=format!("{s}{}{s}",hook.repeat(((seed>>12)%3) as usize));
        let n=k::web_mutation_reply(r.as_bytes(),a,b,c,&mut d).unwrap();
        check(&r,if a==1{stock::host_reply(&r,c!=0)}else{stock::reply_recovery(&r,b!=0,c!=0)},n,&d);
        let choice=format!("{s}/*writes{{*/A/*scheduled{{*/{s}/*}}else{{*/B/*}}scheduled*//*}}else{{*/{s}/*}}writes*/");
        let n=k::web_mutation_request_template(choice.as_bytes(),a,b,&mut d).unwrap();
        check(&choice,Ok(stock::request_template(&choice,a!=0,b!=0)),n,&d);
        let checkpoint=format!("{s}/*control.late-save*//*control.late-restore*/{s}/*control.instance-save*//*control.instance-restore*/");
        let kind=(seed%3) as u8;
        let kept=kind==2;
        let inst=routes::InstanceSlots(&kept);
        let n=k::web_mutation_checkpoint(checkpoint.as_bytes(),a,kind,&mut d).unwrap();
        check(&checkpoint,stock::checkpoint(&checkpoint,a!=0,(kind!=0).then_some(&inst)),n,&d);
        let head=if b==1{"let changed;\n  do{changed=false;"}else{"let changed;do{changed=false;"};
        let g=format!("{s}{head}{s}}}while(changed);");
        let n=k::web_mutation_guard_gates(g.as_bytes(),(p.flags>>4)as u8&1,b,c,&mut d).unwrap();
        check(&g,stock::guard_gates(&p,g.clone(),b==1),n,&d);
        let prep=if c==1{"/*route.prepare*/"}else{"sync();gates();"};
        let t=format!("{s}{prep}commitView();function commitView(){{patch(r,prepared);}}return {{slots:read(),restore(saved.slots);");
        let n=k::web_mutation_route_turn(t.as_bytes(),a,c,b,&mut d).unwrap();
        check(&t,stock::routed(&p,&t,a==1,c==1),n,&d);
        let raw=[(seed>>24)as u8,(seed>>16)as u8,(seed>>8)as u8,seed as u8];
        if std::str::from_utf8(&raw).is_err(){
            assert_eq!(k::web_mutation_inspector(&raw,&mut d).unwrap(),-2);
            bad+=1;
        }
        count+=1;
    }
    println!("{{\"seed\":\"5eed147a\",\"host_masks\":4096,\"per_writer\":{count},\"invalid\":{bad}}}");
}
