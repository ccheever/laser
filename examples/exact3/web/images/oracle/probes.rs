// Some bindings are used only by particular plans and output modes.
// Keep these independent checks separate from the unmodified Rust tests.
extern crate image_k as k;
extern crate image_plan;

#[test]
fn resource_rows() {
    let mut rows = [0; 8];
    let mut text = [0; 8];
    let data = b"\x02\x08\0\0\0assets/a";
    assert_eq!(
        image_plan::web_assets_resource(data, 42, 3, 7, &mut rows, &mut text).unwrap(),
        (1_i64 << 32) + 8
    );
    assert_eq!(rows, [13, 42, 7, 8, 0, 0, 0, 0]);
    assert_eq!(&text, b"assets/a");
}
#[test]
fn file_identity() {
    assert_eq!(k::web_assets_reuse(false, &[], &[]).unwrap(), 1);
    assert_eq!(k::web_assets_reuse(true, &[0; 6], &[1; 6]).unwrap(), 2);
}
#[test]
fn path_outputs() {
    let mut out = [0; 64];
    let n = k::web_assets_hashed_path(b"assets/a.svg", b"1234", &mut out).unwrap();
    assert_eq!(&out[..n as usize], b"assets/a.1234.svg");
    let n = k::web_assets_url(b"assets/a.svg", &mut out).unwrap();
    assert_eq!(&out[..n as usize], b"/assets/a.svg");
}
