use std::cell::Cell;
thread_local!{static REPLY:Cell<i32>=const{Cell::new(0)};static WINDOW:Cell<u32>=const{Cell::new(0)};}
mod bundle {
    pub fn beside(s:&str)->Result<Option<Vec<u8>>,String>{
        assert_eq!(s,"live-atlas.shaders");
        match super::REPLY.get(){0=>Ok(None),1=>Ok(Some(vec![])),_=>Err("cause".into())}
    }
}
mod window {
    pub fn run(_:Vec<u8>,check:bool)->Result<(),String>{
        super::WINDOW.set(3+u32::from(check));Ok(())
    }
}
fn editor(args:Vec<&str>)->Result<(),String>{
    // EDITOR
}
fn hex(s:&str)->String {
    if s.is_empty(){return "-".into()}
    s.bytes().map(|b|format!("{b:02x}")).collect()
}
fn main(){
    for (app,system,words) in [
        // ITEMS
    ] {
        for host in ["linux","macos","other"] {
            println!("gate {app} {} {} {}",host=="macos",host=="linux",if host==system{"-".to_owned()}else{hex(words)});
        }
    }
    for reply in 0..3{
        REPLY.set(reply);
        for args in [vec![],vec![""],vec!["--check-window"],vec!["--check-windox","--check-window"],vec!["--check-windox","--check-windowx"]] {
            let result=editor(args.clone());
            let (code,msg)=match result{Ok(())=>(WINDOW.get(),String::new()),Err(e) if e=="cause"=>(5,String::new()),Err(e)=>(6,e)};
            println!("editor {reply} {code} {} {}",hex(&msg),args.iter().map(|a|hex(a)).collect::<Vec<_>>().join(" "));
        }
    }
}
