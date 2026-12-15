#![allow(dead_code)]
mod k {include!(env!("BINDINGS"));}
type Checked<T>=Result<T,String>;
mod active {pub(crate) use crate::events;}
mod resource{pub mod sources{pub const GATES_END:&str="/*resource.gates.end*/";}}
include!("wire-reference.rs");
fn main(){
    use routes::requests::Transport;
    let mut drawn=vec![0;32768];
    let mut wired=vec![0;32768];
    let mut dst=vec![0;32768];
    let hooks=["/*draw.runtime*/","/*draw.end*/","/*draw.begin*/","/*draw.abort*/",
        "/*request.factory*/","/*request.encode*/","/*request.transport*/","/*request.startup*/",
        "/*request.grant*/","/*request.send*/","/*request.decode*/","entry.controller/*request.retire*/.abort();",
        "entry.controller/*request.retire*/.abort();","/*resource.gates.end*/"];
    let prefix="/*delivery{*/a/*}else{*/b/*}delivery*/".repeat(30);
    let valid=prefix+&hooks.concat();
    let mut state=0xda441872u32;
    let mut samples=std::collections::BTreeSet::new();
    let mut accepted=0;
    let mut refused=0;
    let limit=std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    for i in 0..limit {
        state=state.wrapping_mul(1664525).wrapping_add(1013904223);
        let flags=state>>23;
        let t=Transport{startup:flags&1!=0,development:flags&2!=0,keyed:flags&4!=0,
            mutations:flags&8!=0,app_mutations:flags&16!=0,modules:flags&32!=0};
        let mode=(i%3) as u8;
        let local=state&1!=0;
        let script=["","x","é\n","/*draw.end*/","/*request.factory*/"][(state>>8) as usize%5];
        let draw=(mode!=0).then_some((script,mode==2));
        let hook=hooks[(state>>12) as usize%hooks.len()];
        let source=match i%8{
            0|1=>valid.clone(),
            2=>valid.replacen(hook,"",1),
            3=>valid.replacen(hook,&hook.repeat(2),1),
            4=>valid.replacen("/*delivery{*/","",1),
            5=>valid[..i%valid.len()].to_owned(),
            6=>format!("{}{}","\0".repeat(i%31),valid),
            _=>valid.replacen("/*}else{*/","/*}else{*//*}else{*/",1),
        };
        let want=host::transaction_with_requests(&source,local,flags&64!=0,t,flags&128!=0,flags&256!=0,draw);
        if i<2048 {
            let class=match &want {Ok(_)=>format!("ok {mode} {local}"),Err(message)=>message.clone()};
            if samples.insert(class) {
                use std::fmt::Write;
                let hex=|s:&str|{let mut text=String::new();for b in s.bytes(){write!(&mut text,"{b:02x}").unwrap();}text};
                let (tag,answer)=match &want{Ok(s)=>("Ok",s),Err(e)=>("Err",e)};
                println!("{mode}\t{}\t{flags}\t{}\t{}\t{tag}\t{}",local as u8,hex(&source),hex(script),hex(answer));
            }
        }
        let n=k::web_mutation_wire(source.as_bytes(),script.as_bytes(),mode,local as u8,flags,&mut drawn,&mut wired,&mut dst).unwrap();
        let got=if n>=0{
            accepted+=1;
            Ok(std::str::from_utf8(&dst[..n as usize]).unwrap())
        }else{
            refused+=1;
            let m=if n<=-100 {-100-n}else{k::web_mutation_error(n,&mut dst).unwrap()};
            assert!(m>=0,"case {i} flags {flags} status {n}");
            Err(std::str::from_utf8(&dst[..m as usize]).unwrap())
        };
        assert_eq!(want.as_deref().map_err(String::as_str),got,"case {i} flags {flags} {source:?}");
    }
    println!("{accepted} {refused}");
}
