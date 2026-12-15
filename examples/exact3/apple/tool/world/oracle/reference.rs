#![allow(dead_code)]
use std::path::Path;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
#[path = "build/world_audit.rs"]
mod audit;
use audit::*;
use serde_json::json;

fn main() {
    let package = "exact-game-plant-life";
    let dest = Path::new("world-0.shaders");
    for ok in [false,true] {
        let r = require_verifier_success(ok,package,"ios-sim",dest);
        println!("{}",json!(["verifier",ok,r.is_ok(),r.err().map(|e|e.to_string())]));
    }
    let cases = include_str!("build/world_audit_tests.rs");
    for (i,name) in ["aarch64-apple-ios-sim","aarch64-apple-ios","aarch64-apple-darwin","x86_64-unknown-linux-gnu","aarch64-apple-ios-simX","", "aarch64-apple-iosx","aarch64-apple-darwin!"].iter().enumerate(){
        if i<4 {assert!(cases.contains(name));}
        let r=bake_target_name(name);
        let v=match r.as_deref(){Ok("ios-sim")=>1,Ok("ios")=>2,Ok("macos")=>3,Err(_)=>0,_=>unreachable!()};
        println!("{}",json!(["target",name,v,r.err().map(|e|e.to_string())]));
    }
    let mut seed=17u32;
    for i in 0..40 {
        let mut bytes=b"EXASBND1\x01abcd".to_vec();
        if i<13 {bytes.truncate(i);}
        else if i>13 && i<23 {bytes[i-14]=0;}
        else if i>13 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            bytes[8]=seed as u8;
            bytes.push((seed>>8) as u8);
        }
        let r=verify_asset_bundle_magic(&bytes,package,dest);
        println!("{}",json!(["magic",bytes,r.is_ok(),r.err().map(|e|e.to_string())]));
    }
}
