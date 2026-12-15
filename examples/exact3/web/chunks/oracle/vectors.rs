use reference::{ChunkCapabilities, CspError, DocumentCspPolicy};
use serde_json::json;

fn emit(op: &str, data: &[u8], rows: &[u32], flags: &[u32], rc: i64, text: &str, index: &[u32]) {
    let store: String = data.iter().map(|b| format!("{b:02x}")).collect();
    println!("{}", json!([op, store, rows, flags, rc, text, index]));
}

fn csp(op:&str, policy: &DocumentCspPolicy, answer:Result<String,CspError>) -> Result<String,CspError> {
    let mut store=Vec::new();
    let mut rows=Vec::new();
    for word in policy.inline_script_digests.iter().chain(policy.inline_style_digests).chain(policy.frame_origins) {
        rows.extend([store.len() as u32,word.len() as u32]);
        store.extend(word.as_bytes());
    }
    let flags=[policy.inline_script_digests.len() as u32, policy.inline_style_digests.len() as u32,
               policy.allow_self_scripts as u32,policy.caps.links_wasm as u32,policy.caps.links_verified_workers as u32];
    let rc=match &answer {
        Ok(v)=>v.len() as i64,
        Err(CspError::InvalidDigest)=>-4,
        Err(CspError::InvalidFrameOrigin)=>-5
    };
    emit(op,&store,&rows,&flags,rc,answer.as_deref().unwrap_or(""),&[]);
    answer
}

fn build_document_csp(h:&[&str],caps:ChunkCapabilities)->Result<String,CspError>{
    csp("base",&DocumentCspPolicy{inline_script_digests:h,caps,..Default::default()},reference::build_document_csp(h,caps))
}
fn build_document_csp_with_connect(h:&[&str],caps:ChunkCapabilities,origins:&[&str])->Result<String,CspError>{
    csp("connect",&DocumentCspPolicy{inline_script_digests:h,frame_origins:origins,caps,..Default::default()},
        reference::build_document_csp_with_connect(h,caps,origins))
}
fn build_document_csp_v2(p:&DocumentCspPolicy)->Result<String,CspError>{
    csp("v2",p,reference::build_document_csp_v2(p))
}
fn hashes(data:&[u8]) {
    for (name,answer) in [("url",reference::digest(data)),("inline",reference::inline_digest(data))] {
        emit(name,data,&[],&[],answer.len() as i64,&answer,&[]);
    }
}
fn main(){
    harvested();
    let hash=reference::inline_digest(b"abc");
    let h=hash.as_str();
    let _=build_document_csp(&[],Default::default());
    let _=build_document_csp_with_connect(&[],Default::default(),&[]);
    for n in [0,1,31,32,55,56,63,64,65,119,120,128] {
        hashes(&(0..n).map(|i|(i*77) as u8).collect::<Vec<_>>());
    }
    for flags in 0..8 {
        let caps=ChunkCapabilities{links_wasm:flags&1!=0,links_verified_workers:flags&2!=0};
        let _=build_document_csp(&[h,h],caps);
        let _=build_document_csp_v2(&DocumentCspPolicy{caps,allow_self_scripts:flags&4!=0,..Default::default()});
        let _=build_document_csp_v2(&DocumentCspPolicy{caps,allow_self_scripts:flags&4!=0,
            inline_script_digests:&[h,h], inline_style_digests:&[h,h],frame_origins:&["https://a","https://a"]});
    }
    let _=build_document_csp_with_connect(&[h],Default::default(),&[]);
    for origin in ["ws://","wss://","https://","http://","x","ws://x","http://a","wss://a","https://é","ws://x!"] {
        let _=build_document_csp_with_connect(&[h],Default::default(),&[origin]);
    }
    for b in [0,9,10,31,32,34,35,39,42,47,59,63,92,127] {
        let _=build_document_csp_with_connect(&[h],Default::default(),&[&format!("https://a{}b",char::from(b))]);
    }
    for host in ["A-Z.0-9.a-z","a:","a:0","a:9","a:00000","a:65535","a:65536","a:000000","a:+1",
                 "a:12/","a:1:2","a..b",".a","a.","a.:1",":1","a@b","a_b","é",&"a".repeat(255),&"a".repeat(256)] {
        let _=build_document_csp_v2(&DocumentCspPolicy{frame_origins:&[&format!("https://{host}")],..Default::default()});
    }
    for invalid in [h[..43].to_string(),format!("{h}="),format!("{}A",&h[..43]),format!("{}==",&h[..42]),
                    format!("{}!",&h[..43]),format!("{}?=",&h[..42])] {
        let _=build_document_csp_v2(&DocumentCspPolicy{inline_script_digests:&[&invalid],frame_origins:&["x"],..Default::default()});
    }
}
