// Keep the unmatched URL cases visible and separate from the passing vectors.
use url::Url;
include!(concat!(env!("TMPDIR"), "/origin.rs"));
#[allow(dead_code)]
mod k {
    include!(concat!(env!("TMPDIR"), "/webmodules.rs"));
}

fn main() {
    let mut missed = 0;
    println!("source\trust\tk");
    for source in [
        "https://bücher.example",
        "https://b%C3%BCcher.example",
        "https://東京.example",
        "https://a。example",
        "https://xn--bcher-kva.example",
        "https://xn--",
        "https://xn--a.example",
        "https://a..example",
        "https://مثال.example",
        "https://हिन्दी.example",
        "https://한글.example",
        "https://ä.example",
        "https://Übung.example",
    ] {
        let rust = url_origin(source);
        let mut bytes = [0; 256];
        let n = k::web_preview_origin(source.as_bytes(), &mut bytes).unwrap();
        let actual = (n >= 0).then(|| String::from_utf8(bytes[..n as usize].to_vec()).unwrap());
        if rust != actual {
            missed += 1;
        }
        println!("{source}\t{rust:?}\t{actual:?}");
    }
    if missed > 0 {
        eprintln!("{missed} URL origins differ");
        std::process::exit(1);
    }
}
