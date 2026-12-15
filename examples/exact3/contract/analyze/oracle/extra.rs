use super::{ca, emit, Doc};

pub fn checked(source: &str) {
    let file = contract_syntax::parse(source).unwrap();
    let ck = contract_types::check(&file, |_| false).unwrap();
    emit(7,&Doc::checked(&ck),ca::check_all(&ck).err().unwrap_or_default());
}

pub fn cases() {
    for cap in ["http(\"https://api.example.test\")","http(\"https://other.test\")", "storage", "http(\"http://api.example.test:80\")"] {
        for url in ["https://API.example.test:443/notes/1","http://api.example.test:80/notes","https://user@example.test/path","ftp://api.example.test/file","https:///none"] {
            checked(&format!(r#"app App uses [{cap}]
source oneNote() as shape number
  url "{url}"
component App
  resource first = oneNote() as shape number
  view
    text "Notes"
"#))
        }
    }
}
