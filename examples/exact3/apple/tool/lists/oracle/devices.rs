use std::process::Child;
use std::sync::mpsc::{channel, Receiver};
use std::time::Instant;

fn devices() {
    for name in names() {
        for (which, expected) in stale(name).into_iter().enumerate() {
            println!("{}",json!(["tree",name,which,expected]));
        }
        let body=json!({"checkpoint":name,"failures":[]});
        for line in [
            json!({"eventMessage":body.to_string(),"processID":42,"subsystem":"org.exact.skeleton"}).to_string(),
            json!({"eventMessage":body.to_string(),"processID":-1,"subsystem":"org.exact.launch"}).to_string(),
            json!({"eventMessage":format!("Exact refused {name}")}).to_string(),
            json!({"eventMessage":format!("alertItem {name}")}).to_string(),
            json!({"eventMessage":"{","subsystem":"org.exact.launch"}).to_string(),
            "unrelated".to_owned(),String::new()
        ] {
            let (tx,lines)=channel();
            if !line.is_empty() {tx.send(line.clone()).unwrap();}
            drop(tx);
            let child=Command::new(std::env::current_exe().unwrap())
                .args(["--child","","0"]).spawn().unwrap();
            let stream=Events{child,lines};
            let (tag,pid,message)=match stream.next(Instant::now(),name) {
                Ok(Seen::App(event,pid))=>(0,pid,event.to_string()),
                Ok(Seen::Refusal(reason))=>(1,0,reason),
                Ok(Seen::SystemAlert(reason))=>(2,0,reason),
                Err(reason)=>(4,0,reason.to_string()),
            };
            println!("{}",json!(["event",name,line,tag,pid,message]));
        }
    }
}
