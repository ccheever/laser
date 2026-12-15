include!(env!("BINDINGS"));
include!(env!("REFERENCE"));
include!(env!("TOKEN"));
include!(env!("HREF"));
mod active {pub mod events {include!(env!("EVENT"));}}

type Writer=fn(&[u32],&[u8],&mut [u8])->Result<i64,ffi::LaserError>;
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
    let mut widths=0;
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
        let site=std::str::from_utf8(&raw).ok().map(|text|{
            let width=text.trim().parse::<f64>().ok().filter(|v|*v>0.0&&v.is_finite());
            widths+=width.is_some() as u32;
            let mut answer=vec![1,(text=="placeholder")as u8,0,0,(width.is_some()||matches!(text,"none"|"placeholder"))as u8,0];
            answer.extend(width.unwrap_or_default().to_le_bytes());answer
        });
        check("split_site",ffi::web_split_site,&[1,0,0,0,raw.len() as u32,0,0],&raw,site.as_deref(),i);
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
    println!("{{\"seed\":{},\"per_entry\":{count},\"invalid_scripts\":{invalid},\"anchor_errors\":{refused},\"valid_widths\":{widths}}}",0xf706de91u32);
}
