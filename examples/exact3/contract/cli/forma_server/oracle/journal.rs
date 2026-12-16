use serde_json::{json,Value};
include!("temp_name.rs");
struct Server{ allowed:Vec<String> }
impl Server{
    fn files(&self)->Result<Vec<String>,String>{Ok(self.allowed.clone())}
}
include!("renames.rs");
fn main(){
    let server=Server{allowed:vec!["app.forma".into(),"brand.forma".into(),"lib/main.contract".into()]};
    for line in std::fs::read_to_string("journal.ndjson").unwrap().lines(){
        let src:String=serde_json::from_str(line).unwrap();
        let reply=match server.journal(src.as_bytes()){
            Err(e)=>json!({"error":e}),
            Ok(rows)=>json!({"rows":rows.iter().map(|r| [&r.tmp,&r.file,&r.digest,&r.before]).collect::<Vec<_>>()})
        };
        println!("{reply}");
    }
}
