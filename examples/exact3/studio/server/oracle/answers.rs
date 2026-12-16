// Derive expected bytes from the original format strings and methods.
struct Server {token:String}
fn hex(b:&[u8])->String{ b.iter().map(|c|format!("{c:02x}")).collect() }
fn main(){
    let s=Server{token:"fixture".into()};
    for page in [b"".as_slice(), b"<HEAD>", b"\xff",b"<head>hi<head>",b"<head>\xff",
                 b"<!doctype html><html><head></head><body>ok</body></html>"]{
        let response=s.inject_session_bootstrap(page.to_vec()).map(|v|hex(&v)).unwrap_or("-".into());
        println!("html\t{}\t{response}",hex(page));
    }
    for path in ["", "a%20b", "%2f%3A%2B", "%+f", "%zz%", "%FF", "%ED%A0%80", "%e2%82", "%e2%82x", "%C2%A2", "aé%20", "%%41", "%0", "%00"]{
        println!("decode\t{}\t{}",hex(path.as_bytes()),hex(decode(path).as_bytes()));
    }
    for status in [200u16,400,403,404,405,408,409,413,503] {
        for (code,kind) in ["text/plain", "text/html; charset=utf-8", "application/json",
                          "text/javascript; charset=utf-8", "text/css; charset=utf-8",
                          "application/octet-stream"].iter().enumerate() {
            let body=b"1234567890";
            let launches=u64::MAX;
            let ticks=0u64;
            // HEAD
            println!("head\t{status}\t{code}\t{}",hex(head.as_bytes()));
        }
    }
    // BUSY
    println!("busy\t{}",hex(reply.as_bytes()));
    let bytes:[u8;32]=std::array::from_fn(|i| (i*7) as u8);
    // TOKEN
    println!("token\t{}\t{}",bytes.iter().map(|c|format!("{c:02x}")).collect::<String>(),hex.as_bytes().iter().map(|c|format!("{c:02x}")).collect::<String>());
}
