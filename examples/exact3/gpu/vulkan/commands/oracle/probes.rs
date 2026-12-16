extern crate self as bridge;
include!("../../witness.rs");
use std::cell::Cell;
thread_local! {
    static LAST: Cell<&'static str> = const { Cell::new("") };
    static SUBSTITUTE:String=std::env::var("GV_RUST_ANSWER").unwrap_or_default();
    static FIXED:Option<String>=std::env::var("GV_FIXED").ok();
}
fn witness(name:&'static str){LAST.set(name)}
fn trials()->u64{if std::env::var_os("GV_SMALL").is_some(){128}else{1_000_000}}
fn next(state:&mut u64)->u64{
    *state^=*state<<13; *state^=*state>>7; *state^=*state<<17;
    *state
}
macro_rules! compare {
    ($call:ident,$before:expr,$expected:expr,$status:expr) => {{
        use std::io::Write;
        let before=$before;
        let expected=$expected;
        let status=$status;
        let name=stringify!($call);
        crate::LAST.set("");
        let mut actual=before.clone();
        let code=if crate::SUBSTITUTE.with(|s|s==name) {
            actual=expected.clone();
            status
        }else{bridge::$call(&mut actual).unwrap_or_else(|e|panic!("{name} {e:?} {before:?}"))};
        assert_eq!((code,&actual),(status,&expected),"{name} {before:?}");
        assert_eq!(crate::LAST.get(),name,"missed native call {name}");
        if !std::thread::current().name().unwrap().contains("generated_"){
            println!("witness {name}");
            crate::FIXED.with(|f|if let Some(path)=f{
                writeln!(std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap(),
                    "[\"{}\",{:?},{:?},{}]",name,before,expected,status).unwrap();
            });
        }
        (code,actual)
    }};
}
