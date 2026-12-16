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
#[cfg(compare)]
mod k { include!(env!("BINDINGS")); }
fn one(f:u32)->Result<(),()> {
    let options=Options{development:f&1!=0,fragment:(f&16!=0).then(||"mount".into()),app:if f&4!=0 {b"{}".to_vec()} else {vec![]}};
    let census=Census{session_selection:f&2!=0,agent_manifest:f&8!=0};
    let app_data_wasm_sha256=(f&32!=0).then(||"wasm".to_owned());
    #[cfg(not(compare))]
    let inputs=BTreeMap::from([("app.json".to_string(),b"{}".to_vec()),("b".to_string(),vec![128,0])]);
    #[cfg(compare)]
    let inputs={
        let mut rng=f^0xe31ecbad;
        let mut next=|| {
            rng=rng.wrapping_mul(1664525).wrapping_add(1013904223);
            (rng>>24) as u8
        };
        let mut rows=BTreeMap::new();
        let terms=["","a","a\0","🌉","é","app.json","b","root/file","\n","a\u{301}"];
        for _ in 0..(f%7) {
            let name=terms[next() as usize%terms.len()].to_owned();
            let data:Vec<u8>=(0..next()%96).map(|_|next()).collect();
            rows.insert(name,data);
        }
        rows
    };
    let collected=Collected{fingerprints:b"assets".to_vec()};
    let plan=Plan;
    let (router_key,hash):([u8;32],String)=include!(env!("DIGEST_BODY"));
    #[cfg(compare)] {
        let mut data=Vec::new();
        let mut ends=Vec::new();
        for (name,body) in &inputs {
            data.extend_from_slice(name.as_bytes());
            ends.push(data.len() as u32);
            data.extend_from_slice(body);
            ends.push(data.len() as u32);
        }
        let mut out=[0u8;96];
        let n=k::web_publication_identity(&data,&ends,&collected.fingerprints,
            app_data_wasm_sha256.as_deref().unwrap_or("").as_bytes(),&plan.encode(),
            &options.app,options.fragment.as_deref().unwrap_or("").as_bytes(),
            options.development,census.session_selection,!options.app.is_empty(),census.agent_manifest,
            options.fragment.is_some(),&mut out).unwrap();
        assert_eq!(n,96,"case {f} {inputs:?}");
        assert_eq!(&out[..32],&router_key[..],"case {f} {inputs:?}");
        assert_eq!(&out[32..],hash.as_bytes(),"case {f} {inputs:?}");
    }
    #[cfg(not(compare))] {
    print!("{f} ");
    for b in router_key.into_iter().chain(hash.bytes()) {print!("{b:02x}");}
    println!();
    }
    Ok(())
}
fn main() {
    let mut count=0;
    for f in 0..if cfg!(compare) {1_000_000} else {64} {
        one(f).unwrap();
        count+=1;
    }
    if cfg!(compare) {println!("{count}");}
}
