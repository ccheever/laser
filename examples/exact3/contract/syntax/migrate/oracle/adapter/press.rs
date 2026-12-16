use crate::{Lexer, SyntaxError};
use migration_ffi as k;

pub(super) fn rewrite(src: &str, file: &File) -> Result<String,Vec<SyntaxError>> {
    let tokens=Lexer::tokenize(src,1).map_err(|e| vec![e.into()])?;
    let mut d=Document::encode(file,&tokens);
    let mut dst=vec![0;src.len()+512];
    let mut info=[0;2];
    loop {
        match k::cs_mg_press(src.as_bytes(), &d.owners, &d.attrs, &d.pos, &d.tokens, &d.text,
                             &mut info, &mut dst).unwrap() {
            0 => {
                dst.truncate(info[0] as usize);
                return Ok(String::from_utf8(dst).unwrap());
            }
            1 => {
                let i=info[0] as usize;
                let end=crate::parser::attribute_value_end(&tokens,i).map_err(|e| vec![e])?;
                d.tokens[i*7+5]=end.line;
                d.tokens[i*7+6]=end.end_col;
            }
            2 => {
                let a=&d.attrs[info[1] as usize..];
                dst.truncate(info[0] as usize);
                return Err(vec![SyntaxError{id:"syntax-migrate-press",
                    message:String::from_utf8(dst).unwrap(),span:Span::at(a[2],a[3],a[4],a[15])}]);
            }
            3 => dst.resize(dst.len().checked_mul(2).unwrap(),0),
            _ => panic!("invalid migration document"),
        }
    }
}
