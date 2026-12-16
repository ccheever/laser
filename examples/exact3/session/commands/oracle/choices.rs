use exact_diag::{ids, Applicability, Diagnostic, Fix, Id};
use exact_engine_api::Reply;
use exact_op::{Arg, Outcome, Request};
use exact_session::api::{self, Code, Range, Refused, Until};
use exact_session_host::StyleChange;
use serde_json::Value;

#[allow(unused_variables,dead_code,unused_parens)]
mod reference {
    use super::*;
    include!("private.rs");
    pub(super) fn choose(op:&str,r:&Request)->Choice {
        match op {
            "clock"=>clock(r),"scroll"=>scroll(r),"wait"=>wait(r),"answer"=>answer(r),"ticket"=>ticket(r),
            "set_token"=>token(r).map_err(|d|d.message),"set_style"=>style(r).map_err(|d|d.message),
            "open"=>open(r),"turns_recorded"=>range(r),"verify"=>verify(r),_=>unreachable!()
        }
    }
    pub(super) fn emit() {
        for (u,r,c,w) in include!("close.rs").into_iter().chain([(3,1,1,0),(6,2,2,1001),(1,0,1,1),(1,0,0,u64::MAX)]) {
            for (p,s) in [(0,None),(1,Some("")),(3,Some("file 💾"))] {
                let left=api::Ended{unsaved:u,refused:r,unconfirmed:c,within_ms:w,unstored_replies:p,store_close:s.map(String::from)};
                let mut ds=not_saved(&left).into_iter();
                for (i,present) in [r>0,c>0,u>r+c,p>0,s.is_some()].into_iter().enumerate() {
                    let (msg,lost)=if present {let d=ds.next().unwrap(); (d.message,d.lost.unwrap())}else{Default::default()};
                    println!("{}",json!(["loss",i,u,r,c,w,p,s,msg,lost]));
                }
                assert!(ds.next().is_none());
            }
        }
        for (url,cp,count,list) in [("","",0,vec![]),("/","0.0",1,vec![2]),("/notes/2","13.abcdef",4,vec![0,u64::MAX,0])] {
            let got=settled_at(cp.into(),url.into(),vec![Value::Null;count],list.clone());
            println!("{}",json!(["settled",url,cp,count,list,got.text]));
            for verified in [None,Some(false),Some(true)] {
                println!("{}",json!(["reopen",url,cp,verified,reopen(url,cp,verified)]));
            }
        }
    }
}

fn request(mask:u32,word:&str,host:Option<&'static str>)->Request{
    let has=|i:u32|mask&(1<<i)!=0;
    let arg=|i|has(i).then(||Arg::String(word.into()));
    Request{verb:"test",host,target:has(0).then(||word.into()),argv:vec![],cwd:Default::default(),
        flags:[("handle",has(0)),("since",has(1)),("presented",has(4)),("remove",has(1))].into(),
        args:[("to",arg(0)),("by",arg(1)),("within",None),("settled",has(2).then_some(Arg::Integer(0))),
            ("state",arg(3)),("shows",arg(1)),("body",has(0).then(||Arg::Path(word.into()))),("failed",arg(1)),
            ("status",has(2).then_some(Arg::Integer(599))),("in",arg(1)),("step",arg(0)),("value",arg(0))].into()}
}

fn choices(){
    fn emit(op:&str,mask:u32,word:&str,host:Option<&'static str>){
        let got=reference::choose(op,&request(mask,word,host));
        let result=match got{Ok((tag,n))=>json!([tag,n]),Err(message)=>json!(message)};
        println!("{}",json!([op,mask,word,host,result]));
    }
    for word in ["","+","-1","1","+0","++2","01"," 0","+1 ","+299","settle","Settle","+9007199254740991","+9007199254740992","18446744073709551615","18446744073709551616","0\0","🐾"] {
        emit("clock",1,word,None);
        emit("ticket",1,word,None);
        emit("wait",17,word,None);
    }
    for word in ["","start","end","0","-0","1.",".5","+12e-1","Infinity","-inf","NaN","1e9999","5e-324","0x31","1_2"," 5","5\n"]{
        for mask in [1,2]{emit("scroll",mask,word,None)}
    }
    for host in [None,Some("ios")]{
        for mask in 0..32 {emit("wait",mask,"0",host)}
        for mask in 0..2 {emit("open",mask,"",host)}
    }
    for mask in 0..8 {emit("answer",mask,"",None)}
    for mask in 0..4 {
        for op in ["set_style","turns_recorded","scroll"]{emit(op,mask,"x",None)}
        for host in [None,Some("web"),Some("web#"),Some("web#a#b"),Some("webx"),Some("ios"),Some("we")] {
            emit("set_token",mask,"note.ink",host)
        }
    }
    for mask in 0..2 { emit("verify",mask,"",None) }
    reference::emit();
    reference::policy();
}
