use std::path::{Path,PathBuf};
use std::cell::RefCell;
thread_local! {static SESSION:RefCell<(String,PathBuf,Vec<String>)>=Default::default();}
type Result<T>=std::result::Result<T,String>;
fn swift_module_cache(_: &Path)->PathBuf{SESSION.with(|s|s.borrow().1.clone())}
fn strings(args:&[&str])->Vec<String>{args.iter().map(|s|s.to_string()).collect()}
fn run(_: &str,args:&[String])->Result<String>{
    SESSION.with(|s|{
        s.borrow_mut().2=args.to_owned();
        Ok(s.borrow().0.clone())
    })
}
SWIFT_BODY
CLOCK_BODY
fn field(s:&mut Vec<u8>,v:&str){s.extend((v.len() as u32).to_le_bytes());s.extend(v.as_bytes());}
fn hex(s:&[u8])->String{s.iter().map(|b|format!("{b:02x}")).collect()}
fn main(){
    for (dir,cache) in [("/tmp/out","/caches/swift"),("",""),("some dir/","dir/")] {
        let out=Path::new(dir);
        for help in [
            "-explicit-module-build -cache-compile-job -cas-path\u{2029}",
            "-explicit-module-build -cache-compile-job -cas-path\u{2029}-pch-output-dir",
            "-explicit-module-build -cache-compile-job -pch-output-dir",
            "-explicit-module-build -cas-path -pch-output-dir",
            "-cache-compile-job -cas-path -pch-output-dir",
            "","-explicit-module-build -cache-compile-job -cas-path -pch-output-dir","-explicit-module-buildsss -cache-compile-job -cas-path -pch-output-dir","-fcas-path","-fcache-compile-job -fcas-path","-explicit-module-build\t-cache-compile-job\u{2009}-cas-path\n-pch-output-dir"]{
            SESSION.with(|s| *s.borrow_mut()=(help.into(),cache.into(),vec![]));
            for mode in 0..2 {
                let mut data=vec![];
                let mut bytes=vec![];
                for v in [help,cache,dir]{field(&mut data,v);}
                let result=if mode==0 {cache_flags(out).unwrap()}else{
                    let args=strings(&["clang","-c","Clock.c"]);
                    for v in &args{field(&mut data,v);}
                    clock_object(out,&args).unwrap();
                    SESSION.with(|s|s.borrow().2.clone())
                };
                for v in result{field(&mut bytes,&v);}
                println!("driver\t{mode:02x}{}\t{}",hex(&data),hex(&bytes));
            }
        }
    }
}
