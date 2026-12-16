// Keep run's entire validation prefix through fits. The executable
// outside this harness checks the live providers called by these arms.
use serde_json::{json,Value};
use std::cell::Cell;
thread_local!{static STDOUT:Cell<bool>=const{Cell::new(false)};}
struct ExitCode(Value);
impl ExitCode {
    const SUCCESS:Self=Self(Value::Null);
    fn from(_:u8)->Self{Self(json!([0,if STDOUT.get(){2}else{3}]))}
}
macro_rules! println { ($($arg:tt)*)=>{{STDOUT.set(true);}} }
macro_rules! eprintln { ($($arg:tt)*)=>{{}} }
macro_rules! provider {
    ($name:ident,$f:ident,$op:expr)=>{
        mod $name {
            use super::*;
            pub fn $f(args:&[String])->ExitCode{ExitCode(json!([$op,0,null,null,false,args]))}
        }
    }
}
provider!(forma_import_css,run,7);
provider!(forma_gen,run,9);
provider!(forma_export,run,10);
mod forma_import{
    use super::*;
    pub fn plan_alone(a:&[String])->ExitCode{ExitCode(json!([6,0,null,null,false,a]))}
    pub fn run(a:&[String])->ExitCode{ExitCode(json!([8,0,null,null,false,a]))}
}
mod forma_serve {
    use super::*;
    use std::path::PathBuf;
    include!("stdio.rs");
}
include!("options_body.rs");
fn main(){
    for line in std::fs::read_to_string("args.ndjson").unwrap().lines(){
        let argv:Vec<String>=serde_json::from_str(line).unwrap();
        STDOUT.set(false);
        let got=run(&argv).0;
        std::println!("{}",if got.is_null(){json!([0,1])}else{got});
    }
}
