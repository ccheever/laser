use std::{cell::Cell,io::{Error,ErrorKind,Result as Io},path::PathBuf};
thread_local! {
    static CASE: Cell<u8> = const {Cell::new(0)};
    static TRACE: Cell<u8> = const {Cell::new(0)};
}
fn executable()->Io<PathBuf>{
    TRACE.set(1);
    if CASE.get()==0 {Err(Error::other("no executable"))}
    else {Ok("bin/host".into())}
}
fn load(path:&Path)->Io<Vec<u8>>{
    TRACE.set(TRACE.get()*10+2);
    match CASE.get(){
        1=>Err(Error::new(ErrorKind::NotFound,"gone")),
        2=>Err(Error::other("locked")),
        3=>Ok(Vec::new()),
        4=>Ok(vec![0,255,128]),
        _=>panic!("unexpected read of {path:?}")
    }
}
fn hex(s:&[u8])->String {
    if s.is_empty(){return "-".into()}
    s.iter().map(|b|format!("{b:02x}")).collect()
}
fn main(){
    for name in ["","shaders","δ 引用","folder/bundle"] {
        for start in [6,7] {
            for case in u8::from(start==7)..5 {
                CASE.set(case);
                TRACE.set(0);
                let answer=if start==6 {beside(name)} else {read(Path::new(name))};
                let path=if start==6&&case!=0{Path::new("bin/host").with_file_name(name)}else{name.into()};
                let reason=match case{0=>"no executable",2=>"locked",_=>""};
                let (status,msg)=match answer{
                    Ok(None)=>(3,String::new()),
                    Ok(Some(b))=>{assert_eq!(b,if case==3{vec![]}else{vec![0,255,128]});(2,String::new())},
                    Err(e)=>(if case==0{4}else{5},e)
                };
                println!("shader {start} {case} {} {status} {} {} {}",TRACE.get(),hex(path.to_str().unwrap().as_bytes()),hex(reason.as_bytes()),hex(msg.as_bytes()));
            }
        }
    }
}
