use std::collections::BTreeMap;
use sha2::{Digest,Sha256};
struct Plan;
impl Plan { fn encode(&self)->[u8;3]{ [0,1,255] } }
struct Options { development:bool, fragment:Option<String>, app:Vec<u8> }
struct Census { session_selection:bool, agent_manifest:bool }
struct Collected { fingerprints:Vec<u8> }
mod assets {
    use super::*;
    pub fn fingerprint(h:&mut Sha256,b:&[u8],_:&BTreeMap<String,Vec<u8>>) { h.update(b); }
}
mod delivery {
    use super::*;
    pub fn prepare_for_build(b:&[u8],fragment:bool,digest:&mut Sha256)->Result<Option<Vec<u8>>,()> {
        if fragment || b.is_empty() {return Ok(None);}
        let canonical=b.to_vec();
        include!(env!("DELIVERY_FRAME"));
        Ok(Some(canonical))
    }
}
fn one(f:u32)->Result<(),()> {
    let options=Options{development:f&1!=0,fragment:(f&16!=0).then(||"mount".into()),app:if f&4!=0 {b"{}".to_vec()} else {vec![]}};
    let census=Census{session_selection:f&2!=0,agent_manifest:f&8!=0};
    let app_data_wasm_sha256=(f&32!=0).then(||"wasm".to_owned());
    let inputs=BTreeMap::from([("app.json".to_string(),b"{}".to_vec()),("b".to_string(),vec![128,0])]);
    let collected=Collected{fingerprints:b"assets".to_vec()};
    let plan=Plan;
    let (router_key,hash):([u8;32],String)=include!(env!("DIGEST_BODY"));
    print!("{f} ");
    for b in router_key.into_iter().chain(hash.bytes()) {print!("{b:02x}");}
    println!();
    Ok(())
}
fn main() {
    for f in 0..64 {one(f).unwrap()}
}
