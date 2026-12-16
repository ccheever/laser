#[allow(dead_code, non_snake_case)]
#[path = "vocabulary_render_abi/vocabulary_render.rs"]
mod k;
fn main() {
    let source = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let mut dst = vec![0; 65536];
    let mut scan = vec![0; 32768];
    let actual = k::cl_render_probe(&source, &mut scan, &mut dst).unwrap();
    println!("{actual}");
    assert!(actual <= dst.len() as u64);
    std::fs::write("rendered_vocabulary.rs", &dst[..actual as usize]).unwrap();
    let n = actual as usize;
    assert_eq!(
        k::cl_render_probe(&source, &mut scan, &mut dst[..n - 1]).unwrap(),
        u32::MAX as u64
    );
    assert_eq!(
        k::cl_render_probe(&source, &mut scan, &mut dst[..n]).unwrap(),
        actual
    );
    assert_eq!(&dst[..n], std::fs::read("rendered_vocabulary.rs").unwrap());
}
