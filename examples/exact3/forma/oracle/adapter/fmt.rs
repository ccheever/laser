use crate::{Diagnostic, lex::Line};
use laser_forma as k;

/// Publish only a layout accepted by the K parser.
pub fn format(src: &str) -> Result<String, Vec<Diagnostic>> {
    let s=src.as_bytes();
    let rows=k::forma_lines(s,&mut []).unwrap() as usize;
    let mut width=s.len()+40*rows+128;
    let mut nlines=6*(rows+1);
    loop {
        let mut output=vec![0; width];
        let code=k::forma_format(s,&mut vec![0;nlines],&mut vec![0;width+1],
            &mut vec![0;width],&mut vec![0;width],&mut output).unwrap();
        output.truncate(code as u32 as usize);
        match code>>32 {
            0=>return Ok(String::from_utf8(output).unwrap()),
            1=>return Err(crate::syntax::diagnostics(&output)),
            2=>{width=width.checked_mul(2).unwrap();nlines=nlines.checked_mul(2).unwrap();}
            _=>unreachable!(),
        }
    }
}

fn replace(l:&Line, value:&str, dial:bool) -> String {
    let s=l.text.as_bytes();
    let mut dst=vec![0;s.len()+value.len()+32];
    loop {
        let code=k::forma_value_with(s,value.as_bytes(),dial,&mut vec![0;s.len()+1],
            &mut vec![0;s.len()],&mut dst).unwrap();
        match code>>32 {
            0=>{dst.truncate(code as usize);return String::from_utf8(dst).unwrap();}
            2=>dst.resize(dst.len().checked_mul(2).unwrap(),0),
            _=>unreachable!(),
        }
    }
}
pub(crate) fn dial_with(l:&Line, value:&str) -> String {replace(l,value,true)}
pub(crate) fn token_with(l:&Line, value:&str) -> String {replace(l,value,false)}
