use ct_ffi::ffi;

// Keep const callers source-compatible. Materialize the K literals at
// adapter build time so there is no second policy table.
fn main() {
    let mut buf = [0; 128];
    println!("/// K raster prefixes.\npub const RASTER_DATA_IMAGE_PREFIXES: &[&str] = &[");
    for i in 0..4 {
        let n = ffi::ct_raster_data_image_prefix(i, &mut buf).unwrap() as usize;
        println!("{:?},", std::str::from_utf8(&buf[..n]).unwrap());
    }
    let n = ffi::ct_raster_pattern(&mut buf).unwrap() as usize;
    println!(
        "];\n/// K raster expression.\npub const RASTER_DATA_IMAGE_PATTERN: &str = {:?};",
        std::str::from_utf8(&buf[..n]).unwrap()
    );
}
