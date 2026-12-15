extern crate image_k;
fn image_name(s: &str) -> &str {
    let span = image_k::web_images_name(s.as_bytes()).unwrap();
    let start = (span >> 32) as usize;
    &s[start..][..span as u32 as usize]
}
fn image_call(entry: &str) {
    use std::io::Write;
    if let Some(path) = std::env::var_os("IMAGE_TRACE") {
        let mut f = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(path)
            .unwrap();
        let line = format!(
            "{}\t{}\n",
            std::thread::current().name().unwrap_or("-"),
            entry
        );
        f.write_all(line.as_bytes()).unwrap();
    }
}
