// The driver is compiled beside verbatim private leaf functions from web.
// The full crate harvest runs separately in the workspace.
include!(env!("LEAVES"));
fn hex(b:&str)->String { b.bytes().map(|x|format!("{x:02x}")).collect() }
fn main() {
    let template=include_str!(env!("HEAD_JS"));
    for title in ["\"\"", "\"Field Notes\"", "\"\\u003c/script>é\""] {
        for split in [false,true] {
            let helper=format!("const headDefault={};{}",title,select_template(template,"split-top",split));
            println!("emit {split} {} {}",hex(title),hex(&helper));
        }
    }
    for s in ["/*head.patch-end*/","a/*head.patch-end*/b","", "/*head.patch-end*//*head.patch-end*/","é/*head.patch-end*/✓"] {
        for on in [false,true] {
            let patch=if on {"if(parent===r)documentHead();"} else {""};
            let expected=replace_once(s,"/*head.patch-end*/",patch);
            println!("patch {on} {} {}",hex(s),expected.map(|s|hex(&s)).unwrap_or("-".into()));
        }
    }
    for s in ["", "item", "a#abc", "#", "é##1"] {
        println!("name {} {}",hex(s),hex(&authored_name(s)));
    }
    let fixture=include_str!(env!("STATIC_TEST"));
    for url in fixture.split('"').filter(|s|s.starts_with('/') && !s.contains('\n') && s.len()<60)
        .chain(["","/","///","//a//","a","a/","/a/b","/é/a/","/a?q=b"]) {
        let canonical=url;
        let file=format!("{}/index.html",canonical.trim_matches('/'));
        println!("file {} {}",hex(url),hex(&file));
    }
    for s in ["/","//","/hello#word","/#","/a?x#f","/é","#","a","","https://example.org","//e.t"] {
        let target=s.split('#').next().unwrap();
        let n=if target.starts_with('/') && !target.starts_with("//"){target.len()}else{0};
        println!("cold {} {n}",hex(s));
    }
}
