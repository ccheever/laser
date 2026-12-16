include!("page.rs");
include!("config_cases.rs");
include!("local.rs");
use std::collections::BTreeMap;
include!("attach.rs");

fn main() { local_vectors(); output_vectors(); config_cases();
    let mut seed = 12345u32;
    for path in ["index.html","routes/0.html","404.html","x/y/α.html","x.htm","x.HTML",""] {
        for doc in [b"</body>".as_slice(), b"hello</body></html>", b"no body",
                    b"</body></body>", b"\xff</body>", "λ</body>é".as_bytes(), b""] {
            let mut files = BTreeMap::from([(path.to_string(),doc.to_vec())]);
            attach_prepared(b"{}".to_vec(), &mut files);
            println!("html {} {} {}",hex(path.as_bytes()),hex(doc),hex(&files[path]));
        }
    }
    for _ in 0..24 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let path = "p/".repeat((seed%8) as usize)+"index.html";
        let doc = format!("<!--{seed}--></body>tail");
        let mut files = BTreeMap::from([(path.clone(),doc.as_bytes().to_vec())]);
        attach_prepared(vec![], &mut files);
        println!("html {} {} {}",hex(path.as_bytes()),hex(doc.as_bytes()),hex(&files[&path]));
    }
}

fn hex(s:&[u8])->String {
    s.iter().map(|c|format!("{c:02x}")).collect()
}
