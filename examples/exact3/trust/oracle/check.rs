#[path = "trustabi/trust.rs"]
mod k;
use exact_trust::*;
fn origins() {
    let mut count=0;
    let mut check=|s:&str| {
        for allow in [true,false] {
            assert_eq!(k::trust_valid_origin_url(s.as_bytes(),allow).unwrap(),valid_origin_url(s,allow),"{s}");
            count+=1;
        }
    };
    for name in ["","[::1]","[::]","[::ffff:1.2.3.4]","[::ffff:01.2.3.4]","[1234:2:3:4:5:6:7:8]","[1:2:3:4:5:6:7:8::]","[1::2::3]","127.0.0.1","evil@a","-.foo","a..","foo.","a-","a.b-c","a\u{85}",&"x".repeat(63),&"x".repeat(64)] {
        for suffix in ["",":0",":65535/",":65536",":+3",":00001",":","/%","/%2f","/é","/a:b","/?","/a#z","/\\","/$&'()*+,;=:@"] {
            for scheme in ["http","https","ftp"] {
                check(&format!("{scheme}://{name}{suffix}"));
            }
        }
    }
    let mut seed=17u32;
    let alphabet=b"012abfF8[]:.-/%?@Z\n ";
    for i in 0..4000 {
        let mut s=String::from(if i%2==0 {"https://["} else {"https://"});
        for _ in 0..i%32 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push(alphabet[(seed>>16) as usize%alphabet.len()] as char);
        }
        if i%2==0 {s.push(']');}
        check(&s);
    }
    println!("{count} origins passed");
}
fn main(){ origins(); }
