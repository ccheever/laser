use crate::host::call;
use serde_json::{from_value, json};
use std::path::{Path, PathBuf};
pub fn targets(dir: &Path) -> Result<Vec<Target>, String> {
    let x = call(Path::new(""), 12, json!(dir));
    if let Some(e) = x.as_str() {
        return Err(e.into());
    }
    Ok(from_value(x).unwrap())
}
#[cfg(test)]
#[derive(Clone, Debug, PartialEq, Eq)]
enum Token {
    Ident(String),
    Attr(String),
    Open,
    Close,
    Semi,
    Other,
}
#[cfg(test)]
fn lex(text: &str) -> Vec<Token> {
    let pairs: Vec<(u32, String)> = from_value(call(Path::new(""), 13, json!(text))).unwrap();
    pairs
        .into_iter()
        .map(|(kind, text)| match kind {
            1 => Token::Ident(text),
            2 => Token::Attr(text),
            3 => Token::Open,
            4 => Token::Close,
            5 => Token::Semi,
            6 => Token::Other,
            _ => panic!("K token kind {kind}"),
        })
        .collect()
}
#[cfg(test)]
fn path_attribute(attrs: &[String]) -> Option<String> {
    from_value(call(Path::new(""), 14, json!(attrs))).unwrap()
}
