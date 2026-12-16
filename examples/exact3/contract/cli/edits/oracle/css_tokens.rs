use cssparser::{ParserInput,Parser,TokenSerializationType::*};
use serde_json::json;
fn main() {
    let kinds=[Nothing,Ident,Function,UrlOrBadUrl,DelimMinus,Number,Percentage,Dimension,CDC,OpenParen,AtKeywordOrHash,DelimHash,DelimPercent,DelimAt,DelimDotOrPlus,DelimAssorted,DelimAsterisk,DelimEquals,DelimBar,DashMatch,DelimSlash,SubstringMatch,Other];
    for a in kinds {
        let mut row=0u32;
        for (i,b) in kinds.iter().enumerate(){if a.needs_separator_when_before(*b){row|=1<<i;}}
        println!("{}",json!(row));
    }
    for s in [")","]","}","\n \t\r a","\"[}=\\1e\r .","-\\\nvar(--x)@\\6e #","'abc","'a\\\r\nb'","url(a ","url(a'b)","url(a\\\nb)","url(a(b)","a","z","A","Z","é","_", "0","9","z9","a0","a_","_z","-x","--","--y","--9","name(",
        "url(a)","URL(b)","url( 'z')","url( xx )","url( abc","url(a b)","url(\\b)","var(",
        "12px","1e-3em","-.4e+5%","+.3",".1","0.0","1e","1e-","1.1e3","1.","1_","5%",
        "/*ok*/","/*","/**/","-","#","%","=","|","|=","*","@","@a","#1","^","^=","~","~=","$","$=","/","*=","(","+","?","[","{",".","<!--","-->","---","--a","\"x\"","'a'","'a\\'b'","'a\n","\\x","\\","\\\n","-\\x","a-1","\0","..","a.","Aa9_z-","calc(1px)"] {
        let mut input=ParserInput::new(s);
        let mut parser=Parser::new(&mut input);
        let t=parser.next_including_whitespace_and_comments().unwrap().clone();
        let k=if t.is_parse_error(){255}else{kinds.iter().position(|v|*v==t.serialization_type()).unwrap_or(22)};
        println!("{}",json!([s,k,parser.position().byte_index()]));
    }
}
