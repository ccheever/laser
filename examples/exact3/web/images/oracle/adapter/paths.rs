use crate::image_k as k;
pub(crate) fn hashed_path(name: &str, digest: &str) -> String {
    let mut buf = vec![0; name.len() + 13];
    let n = k::web_assets_hashed_path(name.as_bytes(), digest.as_bytes(), &mut buf).unwrap();
    buf.truncate(n.try_into().unwrap());
    String::from_utf8(buf).unwrap()
}
pub(crate) fn url(source: &str) -> std::borrow::Cow<'_, str> {
    let mut buf = vec![0; source.len() + 1];
    let n = k::web_assets_url(source.as_bytes(), &mut buf).unwrap();
    buf.truncate(n.try_into().unwrap());
    if buf == source.as_bytes() {
        source.into()
    } else {
        String::from_utf8(buf).unwrap().into()
    }
}
pub(crate) fn url_for<'a>(plan: &Plan, source: &'a str) -> std::borrow::Cow<'a, str> {
    let addr = plan
        .facts
        .asset_urls
        .get(crate::image_name(source))
        .map(String::as_str)
        .unwrap_or_default();
    let mut buf = vec![0; source.len() + addr.len() + 1];
    let n = k::web_assets_url_for(source.as_bytes(), addr.as_bytes(), &mut buf).unwrap();
    crate::image_call("url_for");
    buf.truncate(n.try_into().unwrap());
    if buf == source.as_bytes() {
        source.into()
    } else {
        String::from_utf8(buf).unwrap().into()
    }
}
fn digest_hex(bytes: &[u8]) -> String {
    let mut hex = [0; 64];
    assert_eq!(k::web_assets_digest(bytes, &mut hex).unwrap(), 64);
    String::from_utf8(hex.into()).unwrap()
}
