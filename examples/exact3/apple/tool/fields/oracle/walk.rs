use serde_json::{json,Value};
use exact_apple_tool::Result;
struct Simulator;
struct Product;
include!("walk.inc");

fn main() {
    use Case::*;
    for &case in CASES {
        let seeds:&[&str]=match case {
            Blur=>&["","omit","capture","each-edit"],
            SecureAssignment=>&["","capture"],
            _=>&[""],
        };
        for seed in seeds {
            let input=walk(&mut Simulator,&Product,case,seed).unwrap();
            let (requests,turns,completed)=limits(case);
            let mut gates=Vec::new();
            let filename="completed-519.json";
            let steps=input.as_array().unwrap();
            for index in 0..steps.len() {
                let checkpoint=format!("{filename}.{index}");
                gates.push(checkpoint.clone());
                gates.push(format!("{checkpoint}.advance"));
            }
            gates.push(filename.to_string());
            println!("{}",json!(["walk",case as u32,format!("{case:?}"),requests,turns,completed,input,gates.join("\n")]));
        }
    }
}
