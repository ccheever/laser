fn main() {
    assert!(!style::ks_declare(b"", b"", b"", &mut [0; 4], &mut [], &mut []).unwrap());
}
