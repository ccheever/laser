// Compare the same sorted loans, original command order and three fields
// on the two SDK batches harvested from the pinned Rust library.
use std::{collections::BTreeSet, hint::black_box, time::Instant};
type Result<T> = std::result::Result<T,String>;
mod ci { include!(concat!(env!("W"),"/abi/catalogue.rs")); }
mod adapter {
    use super::*;
    include!("encode.rs");
    pub(super) fn linked(rows:&[Vec<String>])->usize {
        let batch=Batch::encode(rows,true).unwrap();
        let (p,t)=batch.members();
        let mut sum=consume(p,t);
        for i in 0..batch.len() {
            let row=batch.command(i);
            sum+=observe(&row,batch.field(i,0).unwrap(),batch.field(i,1).unwrap(),batch.field(i,2).unwrap());
        }
        sum
    }
}
include!("original.rs");
fn consume<'a>(packages:impl IntoIterator<Item=&'a str>,targets:impl IntoIterator<Item=&'a str>)->usize {
    black_box((&packages,&targets));
    packages.into_iter().chain(targets).enumerate().map(|(i,s)|(i+1)*s.len()).sum()
}
fn observe(args:&[String],package:&str,target:&str,dir:&str)->usize {
    black_box((args,package,target,dir));
    args.len()+package.len()+target.len()*3+dir.len()*7
}
fn reference(recipes:&[Vec<String>])->Result<usize> {
    // COLLECT
    let mut sum=consume(packages,targets);
    for row in recipes {
        sum+=observe(row,package(row)?,recipe_target(row)?,flag(row,"--target-dir").unwrap());
    }
    Ok(sum)
}
fn main() {
    let batches:Vec<Vec<Vec<String>>>=include_str!("recipes.txt").split("\n\n").map(|sdk|
        sdk.lines().map(|row|row.split('\t').map(str::to_owned).collect()).collect()).collect();
    assert_eq!(batches.len(),2);
    let mode=std::env::args().nth(1).unwrap();
    for batch in &batches {
        assert_eq!(batch.len(),50);
        if mode=="check" {assert_eq!(reference(batch).unwrap(),adapter::linked(batch));}
    }
    if mode=="check" {return}
    let start=Instant::now();
    for i in 0..10000 {
        let rows=black_box(&batches[i%2]);
        black_box(match mode.as_str(){
            "k"=>adapter::linked(rows),
            "rust"|"control"=>reference(rows).unwrap(),
            _=>unreachable!(),
        });
    }
    println!("{}",start.elapsed().as_nanos());
}
