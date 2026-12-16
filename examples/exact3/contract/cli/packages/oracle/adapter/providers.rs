use cli_k::providers::{cli_endorsed, cli_exported_owner, cli_provider_digest};

fn reply(mut data: Vec<u8>, n: i64) -> Result<Option<String>, String> {
    assert!(n > 0 && n as usize <= data.len());
    data.truncate(n as usize);
    let status = data.remove(0);
    let text = String::from_utf8(data).unwrap();
    match status {
        0 => Ok(None),
        1 => Ok(Some(text)),
        2 => Err(text),
        _ => panic!("invalid provider reply"),
    }
}
pub(crate) fn owner(name: &str, key: Option<&str>) -> Result<String, String> {
    let key = key.unwrap_or("");
    let mut dst = vec![0; (key.len() + name.len()).max(128)];
    let n = cli_exported_owner(name.as_bytes(), key.as_bytes(), &mut dst).unwrap();
    reply(dst, n).map(Option::unwrap)
}
pub(crate) fn target(key: &str, target: Option<&str>) -> Result<Option<String>, String> {
    let target = target.unwrap_or("");
    let mut dst = vec![0; target.len().max(key.len() + 128)];
    let n = cli_endorsed(key.as_bytes(), target.as_bytes(), &mut dst).unwrap();
    reply(dst, n)
}
pub(crate) fn digest(kind: Option<&str>, text: &str) -> Option<String> {
    let mut dst = [0; 64];
    match cli_provider_digest(kind.unwrap_or("").as_bytes(), text.as_bytes(), &mut dst).unwrap() {
        0 => None,
        64 => Some(String::from_utf8(dst.into()).unwrap()),
        _ => panic!("provider digest transport"),
    }
}
