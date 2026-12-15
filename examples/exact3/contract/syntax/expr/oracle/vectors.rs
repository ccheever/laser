use std::io::{self,BufRead};
fn hex(word:&[u8])->String {
    word.iter().map(|b|format!("{b:02x}")).collect()
}
fn main(){
    for line in io::stdin().lock().lines(){
        let src=line.unwrap().replace("\\n","\n");
        let (words,text,answers)=capture::parser::observations(&src);
        let tokens=contract_syntax::Lexer::tokenize(&src,1).unwrap();
        assert_eq!(tokens.len(),answers.len());
        let words:Vec<u8>=words.into_iter().flat_map(u32::to_le_bytes).collect();
        println!("{} {} {}",hex(&words),hex(&text),hex(&answers));
    }
}
