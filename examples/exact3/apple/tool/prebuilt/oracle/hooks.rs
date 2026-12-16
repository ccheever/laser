use std::path::{Path,PathBuf};
type Result<T> = std::result::Result<T,String>;
fn strings(words:&[&str])->Vec<String>{words.iter().map(|s|s.to_string()).collect()}
fn run(tool:&str,args:&[String])->Result<()>{
    print!("{}\t{}\t",tool,args.join("|"));
    Ok(())
}
fn root()->PathBuf{PathBuf::from("checkout")}
mod native_views {
    pub mod reuse {
        pub fn clock_object(_: &std::path::Path,args:&[String])->crate::Result<()>{crate::run("reuse",args)}
    }
}
mod resident {
    use super::*;
    include!("hooks_original.rs");
}
fn main(){
    for simulator in [true,false]{
        for app in ["status-a","inert-a","closed-status-ok","inert-release-post-removed","status","other"]{
            for path in ["target/status-observer","target/status-observer/test","target//./status-observer/test","target/status-observers","target","test/status-observer"]{
                let mut sources=vec![];
                let mut args=vec![];
                resident::status_observation(simulator,app,&root().join(path),&mut sources,&mut args);
                println!("observe\t{simulator}\t{app}\t{path}\t{}\t{}",args.join("|"),sources.iter().map(|s|s.to_str().unwrap()).collect::<Vec<_>>().join("|"));
            }
        }
    }
    for reuse in [true,false]{
        for only in [true,false]{
            let mut args=vec![];
            print!("clock\t{reuse}\t{only}\t");
            resident::compile_clock_object("sim","triple","sdk",Path::new("output"),only,reuse,&mut args).unwrap();
            println!("{}",args.join("|"));
        }
    }
}
