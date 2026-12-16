use std::path::{Path,PathBuf};
use serde_json::{json,Value};
macro_rules! eprintln {($($arg:tt)*)=>{{}}}
macro_rules! println {($($arg:tt)*)=>{{}}}
struct ExitCode(u32);
impl ExitCode {
    const SUCCESS:Self=Self(0);
    fn from(code:u32)->Self{Self(code)}
}
fn write(_: &Path,_:String)->Result<(),std::io::Error>{
    PUBLISHED.set(true);
    Ok(())
}
thread_local!{static PUBLISHED:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
include!("design_body.rs");
fn main(){
    for line in std::fs::read_to_string("design.ndjson").unwrap().lines(){
        let row:Value=serde_json::from_str(line).unwrap();
        let s=row[1].as_str().unwrap();
        let value=match row[0].as_str().unwrap(){
            "path"=>{
                let input=Path::new(s);
                let directory=row[2].as_bool().unwrap();
                json!([app_contract(input,directory), manifest(input,directory), explicit(input)])
            },
            "modes"=>modes(s),
            "profile"=>profile(s,row[2].as_array().unwrap().iter().map(|n| Diagnostic{line:n.as_u64().unwrap() as u32}).collect()),
            "fmt"=>{
                PUBLISHED.set(false);
                let checked=row[2].as_bool().unwrap();
                let original=exact_forma::format(s);
                let code=fmt(Path::new("design.forma"),s,checked).0;
                let action=if original.is_err(){3}else if PUBLISHED.get(){2}else{code};
                json!([original.ok(),action])
            }
            _=>unreachable!()
        };
        std::println!("{value}");
    }
}
