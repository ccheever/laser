// Include the original private reader and public digest verbatim in
// a scratch module with the same standard library imports.
use std::io::{BufRead, BufReader};
include!("wire.rs");
fn main() {
    let source=std::fs::read("lines.bin").unwrap();
    let mut at=0;
    while at<source.len() {
        let n=u32::from_le_bytes(source[at..at+4].try_into().unwrap()) as usize;
        let width=source[at+4] as usize;
        let limit=source[at+5] as usize;
        at+=6;
        let data=&source[at..at+n];
        at+=n;
        let mut reader=BufReader::with_capacity(width,data);
        print!("{}",digest(data));
        while let Some(line)=read_line(&mut reader,limit).unwrap() {
            match line {
                None=>print!(" long"),
                Some(line)=>{
                    let tag=match std::str::from_utf8(&line) {
                        Err(_)=>"invalid",
                        Ok(line) if line.trim().is_empty()=>"blank",
                        _=>"body",
                    };
                    print!(" {tag}/");
                    for b in line {print!("{b:02x}");}
                }
            }
        }
        println!();
    }
}
