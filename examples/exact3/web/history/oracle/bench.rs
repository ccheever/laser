include!(env!("REFERENCE"));
include!(env!("BINDINGS"));
fn main() {
    let script = "α;verdict='Accepted';b;verdict='Accepted';".repeat(40);
    let expected = wire_commit(true,script.clone());
    let rust = std::env::args().nth(1).unwrap()=="rust";
    let start = std::time::Instant::now();
    for _ in 0..10000 {
        let input = std::hint::black_box(&script);
        let output = if rust {
            wire_commit(true,input.clone()).into_bytes()
        } else {
            let mut buf=vec![0;input.len()+32];
            let n=ffi::web_persist_commit(&[1],input.as_bytes(),&mut buf).unwrap();
            buf.truncate(n.try_into().unwrap());
            buf
        };
        assert_eq!(output,expected.as_bytes());
    }
    println!("{}",start.elapsed().as_nanos());
}
