use std::path::{Path,PathBuf};
use serde_json::{json,Value};
include!("record.rs");
fn main(){
    for line in std::fs::read_to_string("publication.ndjson").unwrap().lines(){
        let input:Vec<[String;4]>=serde_json::from_str(line).unwrap();
        let renames=input.into_iter().map(|[tmp,file,digest,before]|Rename{tmp,file,digest,before}).collect::<Vec<_>>();
        let names=parents(renames.iter().map(|r|r.file.as_str()));
        println!("{}",json!([record(&renames).to_string(),names]));
    }
}
