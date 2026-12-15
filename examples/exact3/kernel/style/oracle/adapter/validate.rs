fn write_validate_domain(w: &mut String, schema: &Schema) {
    let bytes = ks_schema_rows(schema);
    let mut dst = vec![0u8; 512];
    loop {
        let n = laser_style::ks_write_validate_domain(&bytes, &mut dst).unwrap();
        match n {
            -1 => panic!("schema: invalid validation row"),
            n if n < 0 => dst.resize(usize::try_from(-2 - n).unwrap(), 0),
            n if n > i64::from(u32::MAX) => {
                let message = std::str::from_utf8(&dst[..(n as u32) as usize]).unwrap();
                panic!("{}", message);
            }
            n => {
                w.push_str(std::str::from_utf8(&dst[..n as usize]).unwrap());
                break;
            }
        }
    }
}
