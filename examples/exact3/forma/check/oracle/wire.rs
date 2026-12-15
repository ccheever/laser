use super::*;
use std::collections::BTreeSet;
fn u(d:&mut Vec<u8>,v:u32){ d.extend(v.to_le_bytes()) }
fn string(d:&mut Vec<u8>,s:&str){u(d,s.len().try_into().unwrap());d.extend(s.as_bytes())}
fn row(op:u32,s:&[u8],x:&[u8],answer:&[u8]){
    let mut d=vec![]; u(&mut d,op);
    for v in [s,x,answer]{u(&mut d,v.len().try_into().unwrap()); d.extend(v);}
    for b in d {print!("{b:02x}")} println!()
}
pub(super) fn harvest(){ limits(); axes_cases(); reg_cases(); kind_rows(); pair_rows(); scope_rows(); walk_rows(); sweep_rows(); stage_rows(); }

fn diagnostic(d:&mut Vec<u8>,e:&Diagnostic){
    u(d,e.line);u(d,e.col);string(d,e.id);string(d,&e.message)
}
