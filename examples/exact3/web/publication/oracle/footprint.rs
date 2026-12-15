// Same binary for both arms. Only one implementation runs per process.
mod k {
    include!(env!("BINDINGS"));
}
include!(env!("PRIVATE_SCRIPT"));

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let laser = args[1] == "k";
    let copies: usize = args[2].parse().unwrap();
    let reps: usize = args[3].parse().unwrap();
    let body = "document.activeElement;window.scrollTo(0);".repeat(copies);
    let s = format!("<script>(()=>{{{body}}})();</script>");
    drop(body);
    let mut out = String::new();
    let start = std::time::Instant::now();
    for _ in 0..reps {
        drop(out);
        let x = std::hint::black_box(s.as_str());
        out = if laser {
            let mut buf = vec![0; x.len()];
            let n = k::web_publication_script(x.as_bytes(), b"", 1, &mut buf).unwrap();
            buf.truncate(n.try_into().unwrap());
            String::from_utf8(buf).unwrap()
        } else {
            sanitize_embed_body(unwrap_script(x), "", HistoryMode::Memory)
        };
        std::hint::black_box(&out);
    }
    let elapsed = start.elapsed().as_nanos();
    std::fs::write(&args[4], out).unwrap();
    std::fs::write(&args[5], format!("{} {elapsed}",s.len())).unwrap();
}
