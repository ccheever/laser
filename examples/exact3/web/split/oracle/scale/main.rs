// Exercise descending keys, maximal shifts in the original insertion sort.
// Inputs are prepared before timing. Both implementations build their own
// index and serialize a fresh census. Check the bytes after each pair.
include!(env!("BINDINGS"));
use std::{collections::BTreeMap, time::Instant};
use serde_json::json;

fn rust(rows: &[(String,String)], n: usize) -> Vec<u8> {
    let urls=rows[..n].iter().map(|(k,v)|(k,format!("/{v}"))).collect::<BTreeMap<_,_>>();
    let entries=rows[n..].iter().map(|(file,route)|(file,json!({
        "template":urls[route],"press":false,"route":route
    }))).collect::<BTreeMap<_,_>>();
    let value=json!({"templates":urls,"patterns":{},"continuation":"/r.js",
        "press":null,"shared_url":null,"entries":entries,"data":true});
    serde_json::to_vec(&value).unwrap()
}

fn main() {
    for n in [1000,10_000,40_000] {
        let rows=(0..n).rev().map(|i|(format!("r{i:05}"),format!("c{i:05}.js")))
            .chain((0..n).rev().map(|i|(format!("d{i:05}.html"),format!("r{i:05}"))))
            .collect::<Vec<_>>();
        let mut data=vec![];
        let mut spans=vec![];
        for (a,b) in &rows {
            for s in [a,b] {
                spans.extend([data.len() as u32,s.len() as u32]);
                data.extend(s.as_bytes());
            }
        }
        let native=||{
            let start=Instant::now();
            let out=rust(&rows,n);
            (out,start.elapsed().as_nanos())
        };
        let laser=||{
            let start=Instant::now();
            let mut order=vec![0;n*2];
            let mut out=vec![0;n*128+512];
            let size=ffi::web_split_census(&data,b"r.js",&spans,n as u32,0,&mut order,&mut out).unwrap();
            out.truncate(usize::try_from(size).unwrap());
            (out,start.elapsed().as_nanos())
        };
        for pair in 0..6 {
            let ((a,t),(b,u))=if pair%2==0 {(native(),laser())} else {
                let k=laser(); (native(),k)
            };
            assert_eq!(a.len(),b.len(),"n={n}");
            assert!(a==b,"n={n}, first mismatch {:?}",a.iter().zip(&b).position(|(a,b)|a!=b));
            if pair>0 {println!("{n} {} {t} {u}",a.len());}
        }
    }
}
