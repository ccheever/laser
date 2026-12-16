use exact_loader::exls::{encode,ExlsManifest,ExlsRow};
use sha2::{Digest,Sha256};
use serde_json::json;

fn main() {
    let mut cases=vec![];
    for (count,h) in [(0,0),(1,0),(2,2),(8,1),(1,16),(9,0),(1,17)] {
        let mut rows=vec![];
        let mut inputs=vec![];
        for i in 0..count {
            let method=if i%2==0 {"POST"} else {"GET"}.to_owned();
            let url=format!("https://example.org/{i}");
            let headers:Vec<_>=(0..h).map(|j|(format!("X-{j}"),format!("value-{i}"))).collect();
            let body=vec![0,255,i];
            inputs.push(json!([method,url,headers,body]));
            rows.push(ExlsRow{method,url,headers,body});
        }
        let output=encode(&ExlsManifest {flags:3,plan_sha256_prefix:Sha256::digest(b"plan")[..8].try_into().unwrap(),pre_url_rows:rows}).ok();
        cases.push(json!([inputs,output]));
    }
    println!("{}",json!(cases));
}
