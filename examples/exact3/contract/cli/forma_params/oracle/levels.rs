use contract::{forma_levels::Designs,forma_params::params_of};
use serde_json::json;
use std::io::Write;
include!("packet.rs");
fn collect(dir:&std::path::Path) {
    let app=params_of(&dir.join("app.contract"));
    let text=std::fs::read_to_string(dir.join("app.forma")).unwrap();
    let vocab=contract_lower::forma_vocab();
    let d=Designs::read("app.forma",Some(&text),&app,&vocab);
    assert!(!app.failed && !app.tokens.is_empty());
    let b=Packet::pack(&d);
    let mut f=std::fs::OpenOptions::new().append(true).create(true).open("designs.tsv").unwrap();
    let tuples=d.app.as_ref().unwrap().axes.iter().map(|a| a.values.len()).product::<usize>();
    let answers:Vec<_>=app.tokens.iter().map(|p|{
        let mut out=json!({"tuples":vec![json!({});tuples]});
        d.annotate(p,&mut out);
        json!([out,d.reaches(p),d.set(p).map(|t|t.name.line),d.reference(&p.param.default)])
    }).collect();
    let hex:String=b.0.iter().map(|c|format!("{c:02x}")).collect();
    writeln!(f,"{}\t{}\t{}",std::thread::current().name().unwrap(),hex,json!(answers)).unwrap();
}
mod forma_serve;
mod forma_levels;
