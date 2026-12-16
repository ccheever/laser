use std::{path::{Path,PathBuf},cell::RefCell};
type Result<T>=std::result::Result<T,Box<dyn std::error::Error>>;
thread_local! {
    static SCRIPT:RefCell<Vec<u8>>=Default::default();
}
fn emit(tag:&str,val:&[u8]) {
    print!("{tag}");
    for byte in val { print!("{byte:02x}"); }
    println!();
}
mod original {
    use super::*;
    mod recipe_runner {
        pub(super) fn cargo(_:Option<usize>){}
    }
    mod store {
        use super::*;
        pub(super) fn remove_if_present(path:&Path)->std::io::Result<()> {
            emit("R",path.as_os_str().as_encoded_bytes());
            if SCRIPT.with(|v|v.borrow().first()==Some(&b'r')) {
                return Err(std::io::Error::other("reset denied"));
            }
            Ok(())
        }
    }
    pub(super) struct DeviceWrapper;
    impl DeviceWrapper {
        fn publish(_: &Path,dir:&Path,_:&[u8])->Result<Self> {
            emit("W",dir.as_os_str().as_encoded_bytes());
            if SCRIPT.with(|v|v.borrow().first()==Some(&b'w')) {return Err("wrap denied".into())}
            Ok(Self)
        }
        fn configure(&self,_:&mut (),_:&mut Vec<String>)->Result<()> {Ok(())}
    }
    fn run_catalogue_command(_: &Path,_:(),_: &str,_:&[String],_:&[PathBuf])->Result<String> {
        let code=SCRIPT.with(|v|v.borrow_mut().remove(0));
        emit("C",&[code]);
        if code==b'e' {return Err("command failed".into())}
        Ok((code as char).to_string())
    }
    fn archive_fresh(path:&Path,output:&str)->Option<bool> {
        emit("A",path.as_os_str().as_encoded_bytes());
        match output {"f"=>Some(true),"b"=>Some(false),"n"=>None,_=>unreachable!()}
    }
    include!("compile_original.rs");
    pub(super) fn target(root:&Path,args:&[String]) {if let Ok(path)=archive_directory(root,args){emit("T",path.as_os_str().as_encoded_bytes())}}
}
fn main(){
    let mut args=std::env::args().skip(1);
    SCRIPT.with(|v|*v.borrow_mut()=args.next().unwrap().into_bytes());
    let root=args.next().unwrap();
    let mut args=args.collect::<Vec<_>>();
    match original::compile_archive(Path::new(&root),&mut args,&[],None,&[]) {
        Ok(value)=>emit("+",value.as_bytes()),
        Err(error)=>emit("-",error.to_string().as_bytes()),
    }
    original::target(Path::new(&root),&args);
    for arg in args {emit("S",arg.as_bytes());}
}
