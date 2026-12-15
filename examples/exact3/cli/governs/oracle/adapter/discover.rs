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
#[derive(PartialEq)]
enum Token {
    Open,
    Close,
    Other,
}
#[cfg(test)]
fn lex(text: &str) -> Vec<Token> {
    let codes: Vec<u32> = from_value(call(Path::new(""), 13, json!(text))).unwrap();
    codes
        .into_iter()
        .map(|n| match n {
            3 => Token::Open,
            4 => Token::Close,
            _ => Token::Other,
        })
        .collect()
}
#[cfg(test)]
fn path_attribute(attrs: &[String]) -> Option<String> {
    from_value(call(Path::new(""), 14, json!(attrs))).unwrap()
}
