use std::{hint::black_box,time::Instant};

fn main(){
    let arg=std::env::args().nth(1).unwrap();
    let mut packages=vec![];
    let mut nodes=vec![];
    for i in 0..64 {
        packages.push(serde_json::json!({"id":format!("{i}"),"name":format!("name{i}"),"manifest_path":format!("/w/tree{i}/Cargo.toml")}));
        nodes.push(serde_json::json!({"id":format!("{i}"),"deps":[{"pkg":format!("{}",(i+1)%64),"dep_kinds":[{"kind":null}]}]}));
    }
    let graph=serde_json::json!({"packages":packages,"resolve":{"nodes":nodes},"workspace_members":["0","31"]}).to_string();
    let record=br#"{"pid":42,"process":"Thu Apr 11 11:22:33 2024"}"#;
    let sample=|which:usize|{
        match which {
            0|1=>{
                let call=if which==0{reference}else{k_graph};
                let decoded=call(black_box(&graph),Path::new("/w"),&["name0"]).unwrap();
                black_box(decoded);
            }
            2=>{black_box(serde_json::from_slice::<BuilderIdentity>(black_box(record)).unwrap());}
            _=>{black_box(k_owner(black_box(record)).unwrap());}
        }
    };
    let batch=|which:usize|{
        let n=if which<2{100}else{100000};
        let t=Instant::now();
        for _ in 0..n {sample(which)}
        t.elapsed().as_nanos() as f64/n as f64
    };
    if let Ok(index)=arg.parse(){batch(index);return}
    assert_eq!(reference(&graph,Path::new("/w"),&["name0"]),k_graph(&graph,Path::new("/w"),&["name0"]));
    assert_eq!(serde_json::from_slice::<BuilderIdentity>(record).unwrap(),k_owner(record).unwrap());
    for i in 0..4 {batch(i);}
    for i in 0..12 {
        for offset in [0,2] {
            let a=batch(offset+i%2);
            let b=batch(offset+1-i%2);
            let (rust,k)=if i%2==0{(a,b)}else{(b,a)};
            println!("{offset} {rust} {k} {}",batch(offset));
        }
    }
}
