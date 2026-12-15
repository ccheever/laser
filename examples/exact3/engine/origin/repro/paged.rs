#[allow(dead_code)]
mod k { include!(env!("EO_URL_ABI")); }

fn compare(s:&str)->bool {
    let rust=exact_core_fetch::normalized_request_url(s);
    let mut dst=vec![0;4*s.len()+16];
    let mut clean=vec![0;s.len()];
    let mut normalized=vec![0;dst.len()];
    let n=k::eo_first_url(s.as_bytes(),&mut vec![0;s.len()],&mut clean,&mut normalized,&mut dst).unwrap() as usize;
    let got=(n!=0).then(||std::str::from_utf8(&dst[..n]).unwrap());
    if s.len()>100 {
        println!("path {} Rust {:?}, K {:?}",s.len()-11,rust.as_ref().map(String::len),got.map(str::len));
    } else {
        println!("{s:?} Rust {rust:?}, K {got:?}");
    }
    rust.as_deref()==got
}
fn main() {
    for size in [16_373,16_374,16_375,65_536] {
        assert!(compare(&format!("https://a/\t{}", "x".repeat(size))));
    }
    // Rust checks the raw authority, then parses the cleaned URL. The
    // latter can end up with an empty port even when the former did not.
    let mut identical=true;
    for s in ["https://a/", "https://a:/", "https://a:\t/", "https://a:\n/",
              "https://\t/example.com", "https://a:80/x"] {
        identical &= compare(s);
    }
    assert!(identical,"first cursor differs");
}
