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
// Only arithmetic NaNs can change sign or payload. Compare every
// other bit, including both zeros, clear colors and blend constants.
fn viewport_nan(name:&str,actual:&mut [u64],expected:&[u64]){
    if !matches!(name,"gv_commands_scopes"|"gv_commands_render"){return}
    let start=expected[0] as usize;
    for (got,want) in actual[start..].chunks_exact_mut(7).zip(expected[start..].chunks_exact(7)){
        if want[0]!=17 || got[0]!=17{continue}
        for j in [2,4]{
            if got[j]<=u32::MAX as u64 && f32::from_bits(got[j] as u32).is_nan() && f32::from_bits(want[j] as u32).is_nan(){got[j]=want[j]}
        }
    }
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
        crate::viewport_nan(name,&mut actual[..],&expected[..]);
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
