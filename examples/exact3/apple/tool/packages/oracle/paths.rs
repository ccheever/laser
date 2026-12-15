use std::path::{Path,PathBuf};
// The volume rejects invalid path bytes. Model only successful filesystem effects.
mod fs {
    use std::path::Path;
    pub fn create_dir_all(_: &Path)->std::io::Result<()> {Ok(())}
    pub fn read(_: impl AsRef<Path>)->std::io::Result<Vec<u8>> {Ok(vec![])}
    pub fn write(_: impl AsRef<Path>,_:Vec<u8>)->std::io::Result<()> {Ok(())}
}
use std::os::unix::ffi::OsStrExt;
use std::cell::RefCell;
type Result<T>=std::result::Result<T,String>;
thread_local! {static TOOLS:RefCell<Vec<Vec<String>>>=Default::default();}
fn run(_: &str,args:&[String])->Result<String>{
    TOOLS.with(|t| t.borrow_mut().push(args.to_owned()));
    Ok(String::new())
}
fn run_swift(_: &[String],_: &Path)->Result<String>{Ok(String::new())}
fn swift_module_cache(_: &Path)->PathBuf {unreachable!()}
fn strings(args:&[&str])->Vec<String>{args.iter().map(|s|s.to_string()).collect()}
mod build {
use super::*;
REUSE_BODY
fn field(s:&mut Vec<u8>,v:&[u8]){s.extend((v.len() as u32).to_le_bytes());s.extend(v);}
fn args_bytes(args:&[String])->Vec<u8>{
    let mut bytes=vec![];
    for v in args { field(&mut bytes,v.as_bytes()); }
    bytes
}
fn hex(s:&[u8])->String{s.iter().map(|b|format!("{b:02x}")).collect()}
fn emit(name:&str,mode:u8,s:&[u8],v:&[u8]){
    println!("{name}\t{mode:02x}{}\t{}",hex(s),hex(v));
}
pub fn harvest(){
    for dir in [b"foo".as_slice(),b"dir//",b"bad-\xff",b"replacement-\xef\xbf\xbd",b""]{
        let out=Path::new(std::ffi::OsStr::from_bytes(dir));
        let clock=clock_object(out,&[]).unwrap();
        let args=strings(&["swiftc","-I",&out.display().to_string()]);
        let (command,object)=host_command(out,&args,&[]).unwrap();
        let api=API_PATH;
        for (mode,path) in [&clock,&api,&object].into_iter().enumerate() {
            emit("artifact",mode as u8,dir,path.as_os_str().as_bytes());
        }
        TOOLS.with(|t|{
            let tools=t.take();
            assert_eq!(tools.len(),3);
            emit("tool_args",0,b"",&args_bytes(&tools[2]));
            emit("tool_args",1,b"",&args_bytes(&tools[0]));
        });
        let mut flags=vec![];
        let sdk=sdk_directory(out,"ExactModules",&mut flags).unwrap();
        emit("tool_args",2,sdk.display().to_string().as_bytes(),&args_bytes(&flags));
        let mut input=(args.len() as u32).to_le_bytes().to_vec();
        field(&mut input,dir);
        for path in [api,object] {field(&mut input,path.display().to_string().as_bytes());}
        input.extend(args_bytes(&args));
        emit("host",0,&input,&args_bytes(&command));
    }
}

}
fn main(){build::harvest()}
