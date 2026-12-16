mod k { include!("commands.rs"); }

use exact_engine_api::Ticket;
include!("row_inputs.rs");
fn generated(){
    page_edges();
    let mut seed=0x70ba835b0019u64;
    let mut tick=||{seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;seed};
    let pieces=["","+",".","-","0","\n","\0","1e-","🐾","NaN","inf","e+","e","_","\u{3000}"];
    let mut valid=[0u32;6];
    let mut count=0;
    for i in 0..std::env::args().nth(1).unwrap().parse::<usize>().unwrap() {
        let n=tick();
        let short=n>>12;
        let s=match i%18{
            0=>format!("+{short}"),1=>format!("++{short}"),2=>format!("{n}"),
            3=>format!("-{short}.{}e{}",n%123,n%700),4=>format!("{}.{}e-{}",short,n,n%400),
            5=>format!("+0{}",n%2000),6=>format!("{}e+{}",n,n%305),7=>"settle".into(),
            8=>"end".into(),9=>"start".into(),10=>" attached\r\n".into(),11=>"\u{85}ready\n".into(),
            12=>format!("web#{}",n),13=>format!("web{}",char::from((n%256) as u8)),
            14=>format!("{}{}","0".repeat((n%128) as usize),n),
            _=>{let mut b=String::new();for _ in 0..n%15{b.push_str(pieces[tick() as usize%pieces.len()])}b},
        };
        let raw=s.as_bytes();
        let mask=(n>>53) as u32;
        let named=mask&1!=0;
        let host=(mask&32!=0).then_some("web");
        let mut r=request(mask,&s,host);
        let tag=|arg:k::SesCliArg| {
            if arg.tag<10 {Ok((arg.tag,arg.value))}
            else{let mut dst=[0;160];let len=k::ses_cli_error(arg.tag,b"",&mut dst).unwrap();Err(String::from_utf8(dst[..len as usize].to_vec()).unwrap())}
        };
        let wait=k::ses_cli_wait(raw,named,mask&2!=0,mask&4!=0,mask&8!=0,mask&16!=0,host.is_some()).unwrap();
        let scroll=k::ses_cli_scroll(named,mask&2!=0,raw).unwrap();
        for (j,(op,arg)) in [("wait",wait),("scroll",scroll)].into_iter().enumerate(){
            let got=tag(arg);
            assert_eq!(got,reference::choose(op,&r),"{op} {mask} {s:?}");
            valid[j]+=got.is_ok() as u32;
        }
        r.target=Some(s.clone());
        for (j,(op,arg)) in [("clock",k::ses_cli_clock(raw).unwrap()),("ticket",k::ses_cli_ticket(raw).unwrap())].into_iter().enumerate(){
            let got=tag(arg);
            assert_eq!(got,reference::choose(op,&r),"{op} {mask} {s:?}");
            valid[2+j]+=(got.is_ok() && (op!="ticket"||arg.tag==0)) as u32;
        }
        let ready=k::ses_cli_ready(raw).unwrap();
        let trimmed=s.trim();
        assert_eq!(ready.tag==0,matches!(trimmed,"ready"|"attached"),"ready {s:?}");
        assert_eq!(ready.value,(((s.len()-s.trim_start().len()) as u64)<<32)|trimmed.len() as u64,"span {s:?}");
        valid[4]+=(ready.tag==0) as u32;
        let token=k::ses_cli_set_token(mask&1!=0,true,true,raw).unwrap();
        assert_eq!(token==1,s.split('#').next()==Some("web"),"token {s:?}");
        valid[5]+=(token==1) as u32;
        let first=tick()%(raw.len() as u64+2);
        let end=tick()%(raw.len() as u64+2);
        assert_eq!(k::ses_cli_inspect(raw,first as u32,end as u32).unwrap(),s.get(first as usize..end as usize).is_some(),"range {s:?}");
        generated_rows(i,n,n.rotate_left(21)^0xc118a2d949363531,&s);
        count+=1;
    }
    assert!(valid.iter().all(|n|*n>0 && *n<count));
    println!("{}",json!({"each":count,"accepted":valid,"entries":["wait","scroll","clock","ticket","ready","set_token"],"ranges":count,"rows_each":count,"rows":["clock_time","fold","refusal","filter","capability","losses","delivery","detail","summary","answering","invalid_utf8"]}));
}
