fn b(s: &[u8]) -> String {
    let bytes: String = s.iter().map(|c| format!("\\x{c:02x}")).collect();
    format!("b\"{bytes}\"")
}
fn case(name: &str, expr: String) {
    println!("@export_abi\npub fn test_{name}() -> bool:\n  facets no_gc, fuel\n  return {expr}\n");
}
use exact_builtins_parity::*;
fn main() {
    for (i,(title,text,url,png)) in [
        (Some("Chart"),Some("Snapshot"),Some("https://example.com/chart"),Some([b"\x89PNG\r\n\x1a\n".as_slice(),&[0;16]].concat())),
        (None,None,None,None),
        (None,None,None,Some(b"not-a-png".to_vec())),
        (None,Some("x"),Some(""),Some(vec![])),
        (None,None,Some("HTTP://東京"),None),
        (None,None,None,Some(vec![0])),
        (Some("alone"),None,None,None),
    ].into_iter().enumerate() {
        let p = SharePayload{title:title.map(Into::into), text:text.map(Into::into),url:url.map(Into::into),png_bytes:png};
        let code = match validate_share_payload(&p) {
            Ok(())=>0, Err(ShareError::EmptyPayload)=>1,
            Err(ShareError::UnsafeUrl(s))=>{assert_eq!(Some(s.as_str()),url);2},
            Err(ShareError::InvalidPngSignature)=>3,
        };
        let mask = url.is_some() as u32 + 2*p.png_bytes.is_some() as u32;
        case(&format!("bi_share{i}"),format!("bi_share(title: {}, text: {}, url: {}, png: {}, mask: {mask})=={code}",b(title.unwrap_or("").as_bytes()),b(text.unwrap_or("").as_bytes()),b(url.unwrap_or("").as_bytes()), b(p.png_bytes.as_deref().unwrap_or_default())));
    }
}
