// Probe each Rust-facing entry with a marked K reply. A pass-through
// must expose the mark even when Rust would produce a successful value.
use contract::{Manifest,native};
#[path="adapter/words.rs"]
mod adapter;
#[allow(dead_code)]
#[path="abi/words.rs"]
mod real;
mod words_abi {
    pub fn cli_native_words(mode:u32,s:&[u8],platform:&[u8],nodes:&mut[u32],buf:&mut[u8],rows:&mut[u32],dst:&mut[u8])->Result<i64,super::real::ffi::LaserError>{
        let count=super::real::ffi::cli_native_words(mode,s,platform,nodes,buf,rows,dst)?;
        assert_eq!(count,1);
        buf[rows[0] as usize]=b'k';
        Ok(count)
    }
}
fn main() {
    let bypass=std::env::args().nth(1).unwrap();
    let m=Manifest{json:serde_json::json!({"data":["a-x"],"hatches":["a-x"],"modules":["a-x"]}),..Default::default()};
    for (mode,name) in ["roster","data_words","hatch_words","hatches_on","hatch_rows"].iter().enumerate() {
        let mode=mode as u32;
        let mut result=if mode==4 {adapter::project(&m,mode,"").unwrap()[0].0.clone()}
            else {adapter::names(&m,mode,"linux").unwrap()[0].clone()};
        if bypass==*name {
            result=match mode {
                0=>native::roster(&m).unwrap()[0].clone(),
                1=>native::data_words(&m).unwrap()[0].clone(),
                2=>native::hatch_words(&m).unwrap()[0].clone(),
                3=>native::hatches_on(&m,"linux").unwrap()[0].clone(),
                _=>native::hatch_rows(&m).unwrap()[0].0.clone()
            };
        }
        if result!="k-x" {println!("bypassed {name}");std::process::exit(7);}
    }
}
