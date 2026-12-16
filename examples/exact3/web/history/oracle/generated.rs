include!(env!("BINDINGS"));
include!(env!("REFERENCE"));
include!(env!("TOKEN"));
include!(env!("HREF"));
use active::events::replace_once;
include!(env!("SELECT"));
mod kept {include!(env!("WIRE"));}
mod active {pub mod events {include!(env!("EVENT"));}}

mod history_ffi { pub use crate::ffi; }
#[derive(Default)]
struct Input {m:Vec<u32>,data:Vec<u8>}
include!("adapter/forward.rs");
fn check(name:&str,f:Writer,m:&[u32],data:&[u8],want:Option<&[u8]>,i:u32) {
    let len=want.map_or(-2,|v|v.len() as i64);
    let mut buf=vec![0xa5;want.map_or(32,|v|v.len())];
    let n=f(m,data,&mut buf);
    if n!=Ok(len)||want.is_some_and(|v|buf!=v) {
        panic!("{name} case {i} {m:?} {data:?} got {n:?} {buf:?}, expected {len} {want:?}")
    }
    if i%127==0 && len>0 {
        buf.pop();
        assert_eq!(f(m,data,&mut buf),Ok(-1),"{name} case {i} {m:?} {data:?}")
    }
}
fn main() {
    let mut seed=0xf706de91u32;
    let mut next=||{seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;seed};
    let tokens=["s0","s1","'","\\","`","\"","\r\n","𐐀","α","$","_","\u{200d}","λ","🕊"," ",
        "write(7,","s0+","()","{","}","]","[","'s0'","function routeHref(","verdict='Accepted';","\0"];
    let mut invalid=0;
    let mut refused=0;
    let mut invalid_widths=0;
    let mut count=0;
    for i in 0..1_000_000u32 {
        let mut source=String::new();
        let from=tokens[next() as usize%tokens.len()];
        let to=tokens[next() as usize%tokens.len()];
        for _ in 0..next()%17 {source.push_str(tokens[next() as usize%tokens.len()]);}
        if i%5==1 {source.push_str(from);}
        if i%4096==0 {source=from.repeat(1024);}
        let mut bytes=source.into_bytes();
        if i%9==0 {bytes.push((i/9) as u8);}
        let s=std::str::from_utf8(&bytes).ok();
        invalid+=s.is_none() as u32;
        let slot=next();
        let index=if i%2==0 {slot}else{next()};
        let init=s.map(|s|wrap_init(&[(slot as usize,0)],index as usize,s.into()));
        check("persist_init",ffi::web_persist_init,&[index,slot],&bytes,init.as_ref().map(|s|s.as_bytes()),i);
        let commit=s.map(|s|wire_commit(i%2!=0,s.into()));
        check("persist_commit",ffi::web_persist_commit,&[i%2],&bytes,commit.as_ref().map(|s|s.as_bytes()),i);
        let result=s.map(|s|{
            let result=wrap_fragment_href(s);
            refused+=result.is_err() as u32;
            let mut out=vec![result.is_err() as u8];
            out.extend(result.unwrap_or_else(|e|e).bytes());out
        });
        check("fragment_href",ffi::web_fragment_href,&[],&bytes,result.as_deref(),i);
        // Feed every UTF-8 input through small loans. The hook, marker and
        // scalars can straddle any boundary. Invalid text must fail in K.
        if let Some(value)=s {
            let part=32+(i%73) as usize;
            assert_eq!(Input::replace_parts(value,from,to,true,part),code_replace(value,from,to),"code {i} {value:?}");
            assert_eq!(Input::hook_parts(value.into(),from,i%2!=0,part),kept::wire(value.into(),from,i%2!=0),"wire {i} {value:?}");
            let mut src=Input{m:vec![i%2],data:bytes.clone()};
            assert_eq!(src.parts(0,part),commit.unwrap().into_bytes(),"commit {i} {value:?}");
            src.m=vec![index,slot];
            assert_eq!(src.parts(1,part),init.unwrap().into_bytes(),"init {i} {value:?}");
            src.m.clear();
            assert_eq!(src.parts(2,part),result.unwrap(),"fragment {i} {value:?}");
        } else {
            assert_eq!(ffi::web_history_part(&[0,1,1,0,1],&bytes,&mut [0;8]),Ok(-2),"invalid part {i} {bytes:?}");
        }
        let mut wire=from.as_bytes().to_vec();wire.extend(&bytes);
        let answer=s.map(|s|{
            let result=kept::wire(s.into(),from,i%2!=0);
            let mut out=vec![result.is_err() as u8];
            out.extend(result.unwrap_or_else(|e|e).bytes());out
        });
        check("kept_wire",ffi::web_kept_wire,&[i%2,from.len() as u32],&wire,answer.as_deref(),i);
        let edited=s.map(|v|v.replace("e=>{e.stopPropagation();","e=>{e.stopPropagation();turn(()=>{").replace("gates();render()}","})}"));
        check("instance_edit",ffi::web_instance_edit,&[2,0],&bytes,edited.as_ref().map(|s|s.as_bytes()),i);
        if let Some(ref want)=edited {
            let a=Input{m:vec![2,0],data:bytes.clone()};
            assert_eq!(a.apply_passes(3,32+(i%73) as usize),want.as_bytes(),"edit {i} {bytes:?}");
        }
        let own=i%2==0;
        let dev=i%3==1;
        let prefix="/*owner-kept{*//*kept-prune{*/a/*}else{*/b/*}kept-prune*//*}else{*/c/*}owner-kept*//*app.key*//*kept-work{*/yes/*}else{*/no/*}kept-work*/";
        let mut session=b"1234567890abcdefhash".to_vec();
        if i%4!=0{session.extend(prefix.bytes());}
        session.extend(&bytes);
        let script=std::str::from_utf8(&session[20..]).ok().map(|v|{
            let prune=select_template(v,"kept-prune",dev&&own);
            let owner=select_template(&prune,"owner-kept",own).replace("/*app.key*/","hash");
            format!("const scopeKey=\"1234567890abcdef\";{}",select_template(&owner,"kept-work",dev&&own))
        });
        check("kept_session",ffi::web_kept_session,&[dev as u32,own as u32,0,16,16,4,20,session.len() as u32-20],&session,script.as_ref().map(|v|v.as_bytes()),i);
        let replaced=s.map(|s|code_replace(s,from,to));
        let n=bytes.len() as u32;
        let m=[0,n,n,from.len() as u32,n+from.len() as u32,to.len() as u32];
        bytes.extend(from.bytes());bytes.extend(to.bytes());
        check("route_instances",ffi::web_route_instances,&m,&bytes,replaced.as_ref().map(|s|s.as_bytes()),i);
        let mut raw=match i%16 {
            0=>vec![(i/16) as u8],
            1=>["NaN","-inf","+INFINITY","1.e","+.","placeholder","none","5e-324","-0","1e309","1e-330",""][next() as usize%11].as_bytes().to_vec(),
            2=>format!("\t+{}e-{}\r",next(),next()%360).into_bytes(),
            3=>format!("\u{3000}.{}\u{a0}",next()).into_bytes(),
            4=>format!("{}{}e+{}",next(),next(),next()%330).into_bytes(),
            5=>format!("{}." ,next()).into_bytes(),
            6=>format!("0.{}1e{}", "0".repeat((next()%900) as usize),next()%999).into_bytes(),
            7=>bytes,
            _=>format!("{}.{}e{}",next(),next(),next() as i32%400).into_bytes(),
        };
        if i%67==0 {raw.push(0);}
        // Valid site inputs use the original Plan and predicates in plan_generated.rs.
        if std::str::from_utf8(&raw).is_err(){
            check("split_site",ffi::web_split_site,&[1,0,0,0,raw.len() as u32,0,0],&raw,None,i);
            invalid_widths+=1;
        }
        let number=match i%7 {
            0=>vec![(i/7) as u8],
            1=>format!("+{}",(u64::from(next())<<32)|u64::from(next())).into_bytes(),
            2=>format!("{}{}",next(),next()).into_bytes(),
            3=>format!("{}{}", "0".repeat((next()%128) as usize),next()).into_bytes(),
            4=>format!(" {} ",next()).into_bytes(),
            5=>["18446744073709551615","18446744073709551616","+","-0",""][next() as usize%5].as_bytes().to_vec(),
            _=>raw,
        };
        let id=std::str::from_utf8(&number).ok().map(|s|match s.parse::<u64>(){
            Ok(v)=>{let mut bytes=vec![1];bytes.extend(v.to_le_bytes());bytes},Err(_)=>vec![0]});
        check("split_stack",ffi::web_split_stack,&[2],&number,id.as_deref(),i);
        count+=1;
    }
    println!("{{\"seed\":{},\"per_entry\":{count},\"invalid_scripts\":{invalid},\"anchor_errors\":{refused},\"invalid_widths\":{invalid_widths}}}",0xf706de91u32);
}
