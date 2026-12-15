use ct_ffi::ffi;

// Keep const callers source-compatible. Materialize the K literals at
// adapter build time so there is no second policy table.
fn main() {
    let mut buf = [0; 128];
    if std::env::args().nth(1).as_deref() == Some("records") {
        let n = ct_ffi::records::ffi::ct_compiler_records(&mut buf).unwrap() as usize;
        let list: Vec<_> = std::str::from_utf8(&buf[..n])
            .unwrap()
            .split_ascii_whitespace()
            .collect();
        println!(
            "/// Compiler record roster from K.\npub const COMPILER_RECORDS: &[&str] = &{:?};",
            list
        );
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("empty") {
        let n = ct_ffi::placeholder::ffi::ct_placeholder_name(&mut buf).unwrap() as usize;
        println!(
            "/// K placeholder constructor name.\npub const EMPTY: &str = {:?};",
            std::str::from_utf8(&buf[..n]).unwrap()
        );
        return;
    }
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
