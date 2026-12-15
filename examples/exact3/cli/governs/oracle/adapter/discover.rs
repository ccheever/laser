use crate::host::call;
use serde_json::json;
use std::path::{Path, PathBuf};
pub fn targets(dir: &Path) -> Result<Vec<Target>, String> {
    let x = call(Path::new(""), 12, dir.to_k());
    if let Some(e) = x.as_str() {
        return Err(e.into());
    }
    Ok(FromK::from_k(x))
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
    let pairs: Vec<(usize, String)> = FromK::from_k(call(Path::new(""), 13, json!(text)));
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
    FromK::from_k(call(Path::new(""), 14, attrs.to_k()))
}
