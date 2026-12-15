fn b(s: &[u8]) -> String {
    let bytes: String = s.iter().map(|c| format!("\\x{c:02x}")).collect();
    format!("b\"{bytes}\"")
}
fn case(name: &str, expr: String) {
    println!("@export_abi\npub fn test_{name}() -> bool:\n  facets no_gc, fuel\n  return {expr}\n");
}
use exact_documents_parity::*;
fn main(){
    for (i,s) in ["content://com.android.contacts/contacts/1","file:///etc/passwd",
     "content://com.android.externalstorage.documents/document/primary%3Anotes.txt",
     "content://com.android.externalstorage.documents/document/primary:demo.txt",
     "content://.documents/tree/","content://a.documents/tree/../x","content://a.documents/tree/\0",
     "content://a.documents/other/x","content://a.documents", ""].into_iter().enumerate(){
        let code=match validate_android_saf_uri(s){
            Ok(t)=>1+t as u32,Err(DocumentsError::InvalidSafUri(u))=>{assert_eq!(u,s);0},x=>panic!("{x:?}")
        };
        case(&format!("doc_saf{i}"),format!("doc_saf({})=={code}",b(s.as_bytes())));
    }
}
