use std::io::{self,BufRead};
fn hex(word:&[u8])->String {
    word.iter().map(|b|format!("{b:02x}")).collect()
}
fn main(){
    for line in io::stdin().lock().lines(){
        let line=line.unwrap();
        let (mode,src)=line.split_once(' ').unwrap();
        let src=src.replace("\\n","\n");
        let ans=capture::parser::observe(&src,mode.parse().unwrap());
        println!("{} {}",hex(src.as_bytes()),hex(&ans));
    }
}
