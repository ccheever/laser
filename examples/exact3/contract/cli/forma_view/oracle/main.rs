use std::{env, hint::black_box, time::Instant};
use serde_json::json;

fn filenames() -> Vec<String> {
    let tests=include_str!(concat!(env!("RUST_TREE"),"/contract/cli/tests/it/forma_serve.rs"));
    let mut names: Vec<_>=tests.split('"').filter(|s|s.ends_with(".tmp")).map(|s|s.trim_start_matches(".exact/").to_owned()).collect();
    assert!(!names.is_empty());
    names.extend(["","forma-.tmp","forma--.tmp","forma-XY.tmp","forma-x.tmp.","Forma-A.tmp","forma-ê.tmp","forma-\0.tmp","forma.journal.tmp"].map(str::to_string));
    for c in "-,/09:@AZ[\u{60}az{".chars(){names.push(format!("forma-{c}.tmp"))}
    names
}
fn main(){
    let names=filenames();
    match env::args().nth(1).as_deref(){
        Some("rust"|"k")=>{
            let k=env::args().nth(1).unwrap()=="k";
            let mut hits=0;
            let t=Instant::now();
            for _ in 0..30000 {
                for s in &names {
                    let s=black_box(s.as_str());
                    hits+=if k {api::cli_fv_temp_name(s.as_bytes()).unwrap()} else {answers::temp_name(s)} as usize;
                }
            }
            println!("{}",json!([t.elapsed().as_nanos(),hits,names.len()*30000]));
        }
        Some("stress")=>{
            let mut seed=713u64;
            let mut count=0;
            for i in 0..1_000_000 {
                seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                let mut name=format!("forma-{}-{}.tmp",seed>>32,i);
                if i%4!=0{
                    let at=seed as usize%name.len();
                    name.replace_range(at..at+1,&char::from((seed>>48) as u8).to_string());
                }
                assert_eq!(api::cli_fv_temp_name(name.as_bytes()).unwrap(),answers::temp_name(&name),"{name:?}");
                count+=1;
            }
            println!("{count}");
        }
        _=>{
            for s in &names {
                println!("{}",json!(["temp",s,answers::temp_name(s)]));
            }
        }
    }
}
