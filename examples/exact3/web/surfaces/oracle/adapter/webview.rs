pub fn webview_bridge_brotli_bytes() -> usize {
    let mut bytes = vec![0; 65536];
    let mut options = [0; 2];
    let n = surfaces::web_webview_bridge_brotli_bytes(&mut bytes, &mut options).unwrap();
    super::compressed_size(&bytes[..usize::try_from(n).unwrap()], options)
}
