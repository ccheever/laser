include!("select.rs");
fn hex(s: &str) -> String {
    s.as_bytes().iter().map(|b| format!("{b:02x}")).collect()
}
fn main() {
    let runtime = include_str!(concat!(env!("RUST_TREE"), "/web/src/resource.js"));
    println!("runtime\t{}",hex(runtime));
    for enabled in [false,true] {
        println!("template\t{}\t{}",enabled as u8,hex(&select_template(runtime,"reask",enabled)));
    }
    let feed = include_str!(concat!(env!("RUST_TREE"), "/apps/web-fixture/feed/app.contract"));
    let url=feed.split_once("url \"").unwrap().1.split('"').next().unwrap();
    let mut cases=vec!["","--","AZaz09-._~","\"<>%$&+=","Ω/😀","/","a\0b"," \n","!()*'"];
    cases.extend(feed.lines().filter(|line|line.contains("resource ")).map(|line|line.split('"').nth(1).unwrap()));
    for s in [url,"{kind}/x/{kind}?a={other}","{{kind}}","{","{kinx}","/","{kind}"] {
        for value in &cases {
            let encoded=encode(value);
            println!("substitute\t{}\t{}\t{}",hex(s),hex(value),hex(&s.replace("{kind}",&encoded)));
        }
    }
    for flags in 0..16u8 {
        println!("script\t{}\t{}",flags,hex(&script(flags)));
    }
}
