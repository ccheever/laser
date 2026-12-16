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
                    hits+=if k {fv_bindings::cli_fv_temp_name(s.as_bytes()).unwrap()} else {answers::temp_name(s)} as usize;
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
                assert_eq!(fv_bindings::cli_fv_temp_name(name.as_bytes()).unwrap(),answers::temp_name(&name),"{name:?}");
                count+=1;
            }
            println!("{count}");
        }
        _=>{
            answer_vectors();
            for s in &names {
                println!("{}",json!(["temp",s,answers::temp_name(s)]));
            }
        }
    }
}

use fv::Loan;
fn vector(op:u32,arg:u64,loan:Loan,expected:serde_json::Value){
    let packet=loan.packet();
    let text=expected.to_string();
    let mut dst=vec![0;text.len()];
    let n=fv_bindings::cli_fv_write(op,arg,&packet,&mut dst).unwrap();
    assert_eq!(n,text.len() as i64,"op {op}: {text}");
    assert_eq!(std::str::from_utf8(&dst).unwrap(),text,"op {op}");
    println!("{}",json!([op,arg,packet,text]));
}
fn answer_vectors(){
    use exact_forma::Diagnostic;
    let folding=exact_forma::check("forma t\n\nicons\n  icon.a = icon(sf \"star\")\n",&contract_lower::forma_vocab()).unwrap();
    for name in ["icon.a","icon","", "€\n\"\\\t"]{
        let mut loan=Loan::default();
        loan.text(name);
        for icon in &folding.icons{loan.text(&icon.name)}
        vector(1,0,loan,answers::no_token(&folding,name));
    }
    let ds=[Diagnostic{id:"forma-kind",message:"é\n\t\"\u{0}".into(),line:0,col:u32::MAX},
            Diagnostic{id:"x",message:"".into(),line:1234,col:2}];
    for d in &ds{
        for declared in [None,Some("owner"),Some("")]{
            let mut loan=Loan::default();
            loan.text("app"); loan.opt(declared);loan.diag(d);
            vector(2,0,loan,answers::diagnostic(declared.unwrap_or("app"),d));
        }
    }
    for n in 0..=ds.len(){
        let mut loan=Loan::default();
        loan.text("app.forma");
        for d in &ds[..n]{loan.diag(d)}
        vector(3,0,loan,answers::refused("app.forma",ds[..n].to_vec()));
    }
    let mut axes=exact_forma::parse("forma t\n\naxes\n  zoom = a | b | c\n  density = regular | compact\n").unwrap().axes;
    axes.push(axes[0].clone());
    for n in 0..=axes.len(){
        for tuple in [0,1,2,3,4,5,6,usize::MAX]{
            let mut loan=Loan::default();
            loan.axes(&axes[..n]);
            vector(4,tuple as u64,loan,answers::modes_of(&axes[..n],tuple));
        }
    }
}
