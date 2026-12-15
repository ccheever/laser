#[allow(dead_code)]
mod k { include!(env!("EO_URL_ABI")); }
fn main() {
    // A tab triggers URL preprocessing. Give both sides ample output space.
    for size in [16_374,16_375] {
        let s=format!("https://a/\t{}", "x".repeat(size));
        let rust=exact_core_fetch::normalized_request_url(&s);
        let mut dst=vec![0;3*s.len()+16];
        let n=k::eo_first_url(s.as_bytes(),&mut dst).unwrap() as usize;
        let got=(n!=0).then(||std::str::from_utf8(&dst[..n]).unwrap());
        println!("path {size} Rust {:?}, K {:?}",rust.as_ref().map(String::len),got.map(str::len));
        assert!(rust.as_deref()==got,"first cursor differs");
    }
}
