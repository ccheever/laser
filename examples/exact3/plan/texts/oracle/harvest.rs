use exact_plan::strings::*;
use std::io::{self,Write};

fn vector(op:u8, input:&[u8], expected:&[u8]) {
    let mut stdout=io::stdout().lock();
    stdout.write_all(&[op]).unwrap();
    for bytes in [input,expected] {
        stdout.write_all(&(bytes.len() as u32).to_le_bytes()).unwrap();
        stdout.write_all(bytes).unwrap();
    }
}

fn main(){
    for s in ["","ca-gregory-hc-h23","hc-h11-hc-h12","HC-H12","hc-h24","u-Hc-h23-n","hc","hc-h123"] {
        let c = hour_cycle(s).map_or(0,|s|s[1..].parse::<u8>().unwrap());
        vector(1,s.as_bytes(),&[c]);
    }
}
