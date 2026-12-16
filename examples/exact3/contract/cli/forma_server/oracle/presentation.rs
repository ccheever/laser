use serde_json::{json,Value};
mod exact_forma{
    pub struct Folding(pub String);
    impl Folding {pub fn ir(&self)->String{self.0.clone()}}
    pub fn parse(_: &str)->Result<(),()>{Ok(())}
}
mod contract_lower {pub fn forma_vocab(){}}
mod contract {
    pub mod forma_params {
        use serde_json::Value;
        pub struct Design {pub library:bool}
        pub struct AppParams {pub tokens:Vec<()>,pub library:Vec<((),(),Design)>,pub comps:Value,pub lib:Value}
        pub fn hide(v:&mut Value){v.as_object_mut().unwrap().remove("hidden");}
        pub fn components(a:&AppParams,_:Option<&()>,_:&())->Value{a.comps.clone()}
        pub fn library(a:&AppParams,_:Option<&()>)->Value{a.lib.clone()}
    }
}
include!("ir_impl.rs");
fn main(){
    use contract::forma_params::*;
    for s in std::fs::read_to_string("ir.ndjson").unwrap().lines(){
        let (original,params,exported,comps,lib):(String,bool,bool,Value,Option<Value>)=serde_json::from_str(s).unwrap();
        let mut hidden=serde_json::from_str::<Value>(&original).unwrap_or(json!({}));
        hide(&mut hidden);
        let a=AppParams{tokens:vec![();params as usize],library:lib.iter().map(|_|((),(),Design{library:exported})).collect(),
            comps,lib:lib.unwrap_or(Value::Null)};
        println!("{}",json!([hidden.to_string(),ir("",&a,&exact_forma::Folding(original))]));
    }
}
