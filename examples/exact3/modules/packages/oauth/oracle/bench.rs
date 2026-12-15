const ROUNDS: usize = 20000;
fn once(laser: bool) -> String {
    let s = std::hint::black_box("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk");
    if !laser {
        return exact_pkg_oauth::pkce_s256_challenge(s).unwrap();
    }
    let mut dst = vec![0; 43];
    let n = k::oa_pkce_s256_challenge(s.as_bytes(), &mut dst).unwrap();
    dst.truncate(usize::try_from(n).unwrap());
    String::from_utf8(dst).unwrap()
}
